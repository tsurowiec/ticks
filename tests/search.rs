use app::http::handlers::{search, sessions};
use app::models::{Task, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_search_page_has_only_the_users_open_and_recently_completed_tasks(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    create!(Task::factory() { user: &user, title: "Long ago" })
        .await?
        .complete()
        .await?;

    app.travel(3.days());

    create!(Task::factory() { user: &user, title: "Just now" })
        .await?
        .complete()
        .await?;
    create!(Task::factory() { user: &user, title: "Open" }).await?;

    Task::factory().create().await?;

    app.get("/search")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Search")
        .has_count("tasks", 1)
        .equals("tasks.0.title", "Open")
        .has_count("recentlyCompleted", 1)
        .equals("recentlyCompleted.0.title", "Just now");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_search(app: Application) {
    app.get("/search").await.assert_redirect_to_route(sessions::create, ());
}

#[laravel::test]
async fn changing_a_task_from_the_search_page_stays_there(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() { user: &user }).await?;
    let completion = format!("/tasks/{}/completion", task.id);

    app.post(&completion)
        .from("/search")
        .acting_as(&user)
        .await
        .assert_redirect_to_route(search::show, ());

    app.delete(&completion)
        .from("/search")
        .acting_as(&user)
        .await
        .assert_redirect_to_route(search::show, ());

    app.delete(format!("/tasks/{}", task.id))
        .from("/search")
        .acting_as(&user)
        .await
        .assert_redirect_to_route(search::show, ());

    Ok(())
}
