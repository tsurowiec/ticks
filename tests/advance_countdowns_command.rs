use app::models::{RepeatUnit, Task, TaskKind, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

#[laravel::test]
async fn a_passed_birthday_is_replaced_by_the_next_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let birthday = create!(Task::factory() {
        user: &user,
        kind: TaskKind::Countdown,
        due_date: date(2027, 3, 27),
        base_date: date(1977, 3, 27),
        repeat_every: 1,
        repeat_unit: RepeatUnit::Years,
    })
    .await?;

    app.travel_to("2027-03-27T12:00:00Z".parse::<Timestamp>()?);
    app.command("countdowns:advance").await.assert_successful();
    app.assert_database_count("tasks", 1).await;

    app.travel_to("2027-03-28T12:00:00Z".parse::<Timestamp>()?);
    app.command("countdowns:advance").await.assert_successful();
    app.command("countdowns:advance").await.assert_successful();
    app.assert_database_count("tasks", 2).await;

    let next = Task::query()
        .filter(Task::completed_at.is_null())
        .first_or_fail()
        .await?;

    assert_eq!(next.previous_task_id, Some(birthday.id));
    assert_eq!(next.kind, TaskKind::Countdown);
    assert_eq!(next.due_date, Some(date(2028, 3, 27)));
    assert_eq!(next.base_date, Some(date(1977, 3, 27)));

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("tasks", 1)
        .has_count("recentlyCompleted", 0);

    Ok(())
}

#[laravel::test]
async fn missed_intervals_are_caught_up(app: Application) -> laravel::Result<()> {
    create!(Task::factory() {
        kind: TaskKind::Countdown,
        due_date: date(2027, 1, 1),
        repeat_every: 1,
        repeat_unit: RepeatUnit::Weeks,
    })
    .await?;

    app.travel_to("2027-01-20T12:00:00Z".parse::<Timestamp>()?);
    app.command("countdowns:advance").await.assert_successful();

    let next = Task::query()
        .filter(Task::completed_at.is_null())
        .first_or_fail()
        .await?;

    assert_eq!((next.occurrence, next.due_date), (4, Some(date(2027, 1, 22))));

    Ok(())
}

#[laravel::test]
async fn countdowns_end_after_their_count_or_without_an_interval(app: Application) -> laravel::Result<()> {
    create!(Task::factory() { kind: TaskKind::Countdown, due_date: date(2027, 1, 1) }).await?;
    create!(Task::factory() {
        kind: TaskKind::Countdown,
        due_date: date(2027, 1, 1),
        repeat_every: 1,
        repeat_unit: RepeatUnit::Days,
        count: 2,
    })
    .await?;

    app.travel_to("2027-01-20T12:00:00Z".parse::<Timestamp>()?);
    app.command("countdowns:advance").await.assert_successful();

    app.assert_database_count("tasks", 3).await;
    assert!(!Task::query().filter(Task::completed_at.is_null()).exists().await?);

    Ok(())
}

#[laravel::test]
async fn overdue_tasks_are_left_alone(app: Application) -> laravel::Result<()> {
    let task = create!(Task::factory() { due_date: date(2027, 1, 1) }).await?;

    app.travel_to("2027-01-20T12:00:00Z".parse::<Timestamp>()?);
    app.command("countdowns:advance").await.assert_successful();

    assert!(Task::find_or_fail(task.id).await?.completed_at.is_none());

    Ok(())
}
