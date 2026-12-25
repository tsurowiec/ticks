use app::http::handlers::{home, sessions};
use app::models::{RepeatFrom, RepeatUnit, Task, TaskKind, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

#[laravel::test]
async fn completing_a_task_creates_the_next_occurrence_until_the_count_is_reached(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    create!(Task::factory() {
        user: &user,
        due_date: date(2027, 1, 10),
        repeat_every: 2,
        repeat_unit: RepeatUnit::Weeks,
        repeat_from: RepeatFrom::DueDate,
        count: 3,
    })
    .await?;

    for (occurrence, due_date) in [(1, date(2027, 1, 10)), (2, date(2027, 1, 24)), (3, date(2027, 2, 7))] {
        let task = Task::query()
            .filter(Task::completed_at.is_null())
            .first_or_fail()
            .await?;

        assert_eq!((task.occurrence, task.count), (occurrence, Some(3)));
        assert_eq!(task.due_date, Some(due_date));

        app.post(format!("/tasks/{}/completion", task.id))
            .acting_as(&user)
            .await
            .assert_redirect_to_route(home::show, ());
    }

    app.assert_database_count("tasks", 3).await;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("tasks", 0);

    Ok(())
}

#[laravel::test]
async fn the_next_due_date_can_follow_the_completed_date(app: Application) -> laravel::Result<()> {
    app.travel_to("2027-03-05T12:00:00Z".parse::<laravel::time::Timestamp>()?);

    let task = create!(Task::factory() {
        due_date: date(2027, 1, 10),
        repeat_every: 1,
        repeat_unit: RepeatUnit::Months,
        repeat_from: RepeatFrom::CompletedDate,
        count: 4,
    })
    .await?;

    let next = task.complete().await?.expect("a next occurrence");

    assert_eq!((next.occurrence, next.count), (2, Some(4)));
    assert_eq!(next.due_date, Some(date(2027, 4, 5)));

    Ok(())
}

#[laravel::test]
async fn completing_twice_creates_one_next_task(app: Application) -> laravel::Result<()> {
    let task = create!(Task::factory() {
        repeat_every: 1,
        repeat_unit: RepeatUnit::Days,
        repeat_from: RepeatFrom::CompletedDate,
        count: 4,
    })
    .await?;

    assert!(task.complete().await?.is_some());
    assert!(task.complete().await?.is_none());

    app.assert_database_count("tasks", 2).await;

    Ok(())
}

#[laravel::test]
async fn only_the_owner_can_complete_a_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = Task::factory().create().await?;

    app.post(format!("/tasks/{}/completion", task.id))
        .await
        .assert_redirect_to_route(sessions::create, ());

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.delete(format!("/tasks/{}/completion", task.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    assert!(Task::find_or_fail(task.id).await?.completed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn a_repeating_task_without_a_count_repeats_forever(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .form([
            ("title", "Stretch"),
            ("repeat_every", "1"),
            ("repeat_unit", "days"),
            ("repeat_from", "completed_date"),
            ("count", ""),
        ])
        .await
        .assert_redirect_to_route(home::show, ());

    let mut task = Task::query().first_or_fail().await?;

    for occurrence in 2..=5 {
        task = task.complete().await?.expect("a next occurrence");

        assert_eq!((task.occurrence, task.count), (occurrence, None));
    }

    Ok(())
}

#[laravel::test]
async fn reopening_a_task_removes_the_next_occurrence(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() {
        user: &user,
        repeat_every: 1,
        repeat_unit: RepeatUnit::Days,
        repeat_from: RepeatFrom::CompletedDate,
        count: 4,
    })
    .await?;

    let next = task.complete().await?.expect("a next occurrence");

    app.delete(format!("/tasks/{}/completion", task.id))
        .acting_as(&user)
        .await
        .assert_redirect_to_route(home::show, ());

    app.assert_model_missing(&next).await;

    let task = Task::find_or_fail(task.id).await?;
    assert!(task.completed_at.is_none());

    let next = task.complete().await?.expect("a next occurrence");
    assert_eq!(next.occurrence, 2);

    Ok(())
}

#[laravel::test]
async fn a_task_stays_completed_while_the_next_one_is(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() {
        user: &user,
        repeat_every: 1,
        repeat_unit: RepeatUnit::Days,
        repeat_from: RepeatFrom::CompletedDate,
    })
    .await?;

    let next = task.complete().await?.expect("a next occurrence");
    next.complete().await?;

    app.delete(format!("/tasks/{}/completion", task.id))
        .acting_as(&user)
        .await
        .assert_redirect_to_route(home::show, ());

    assert!(Task::find_or_fail(task.id).await?.completed_at.is_some());
    app.assert_database_count("tasks", 3).await;

    Ok(())
}

#[laravel::test]
async fn countdowns_cannot_be_completed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() {
        user: &user,
        kind: TaskKind::Countdown,
        due_date: date(2027, 7, 1),
    })
    .await?;

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    assert!(Task::find_or_fail(task.id).await?.completed_at.is_none());

    Ok(())
}
