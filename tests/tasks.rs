use app::http::handlers::{home, sessions};
use app::models::{RepeatFrom, RepeatUnit, Task, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_add_tasks(app: Application) {
    app.get("/tasks/create")
        .await
        .assert_redirect_to_route(sessions::create, ());

    app.post("/tasks")
        .form([("title", "Water the plants")])
        .await
        .assert_redirect_to_route(sessions::create, ());

    app.assert_database_count("tasks", 0).await;
}

#[laravel::test]
async fn users_can_see_the_task_form(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/tasks/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("tasks/Create");

    Ok(())
}

#[laravel::test]
async fn users_can_add_a_repeating_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .form([
            ("title", "Water the plants"),
            ("due_date", "2027-01-15"),
            ("link", "https://example.com/plants"),
            ("description", "Not the cactus."),
            ("repeat_every", "2"),
            ("repeat_unit", "weeks"),
            ("repeat_from", "completed_date"),
            ("count", "3"),
        ])
        .await
        .assert_redirect_to_route(home::show, ());

    let task = Task::query().first_or_fail().await?;

    assert_eq!(task.user_id, user.id);
    assert_eq!(task.title, "Water the plants");
    assert_eq!(task.due_date, Some("2027-01-15".parse()?));
    assert_eq!(task.link.as_deref(), Some("https://example.com/plants"));
    assert_eq!(task.description.as_deref(), Some("Not the cactus."));
    assert_eq!(task.repeat_every, Some(2));
    assert_eq!(task.repeat_unit, Some(RepeatUnit::Weeks));
    assert_eq!(task.repeat_from, Some(RepeatFrom::CompletedDate));
    assert_eq!(task.count, 3);

    Ok(())
}

#[laravel::test]
async fn only_a_title_is_needed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .form([
            ("title", "Buy milk"),
            ("due_date", ""),
            ("link", ""),
            ("description", ""),
            ("repeat_unit", ""),
        ])
        .await
        .assert_redirect_to_route(home::show, ());

    let task = Task::query().first_or_fail().await?;

    assert_eq!(task.due_date, None);
    assert_eq!(task.repeat_unit, None);
    assert_eq!(task.count, 1);

    Ok(())
}

#[laravel::test]
async fn invalid_tasks_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .form([
            ("title", ""),
            ("due_date", "2027-02-30"),
            ("link", "javascript:alert(1)"),
            ("repeat_unit", "weeks"),
            ("count", "0"),
        ])
        .await
        .assert_invalid(&["title", "due_date", "link", "repeat_every", "repeat_from", "count"]);

    app.assert_database_count("tasks", 0).await;

    Ok(())
}

#[laravel::test]
async fn repeat_options_need_an_interval(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .form([("title", "Buy milk"), ("repeat_from", "completed_date"), ("count", "3")])
        .await
        .assert_invalid(&["repeat_from", "count"]);

    Ok(())
}

#[laravel::test]
async fn repeating_from_the_due_date_needs_a_due_date(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .form([
            ("title", "Pay rent"),
            ("repeat_every", "1"),
            ("repeat_unit", "months"),
            ("repeat_from", "due_date"),
            ("count", "1"),
        ])
        .await
        .assert_invalid(&["due_date"]);

    Ok(())
}
