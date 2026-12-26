use app::http::handlers::sessions;
use app::models::{Task, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

#[laravel::test]
async fn the_home_page_renders(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "Taylor@Example.com" }).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .equals(
            "auth.user.avatarUrl",
            "https://gravatar.com/avatar/6f666aedca03c6514c6fea1701241e1db06bdfe964b8ee1ae08a6d47cdf8fa56?s=144&d=blank",
        );

    Ok(())
}

#[laravel::test]
async fn page_titles_include_the_app_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let name = &laravel::config().app.name;

    app.get("/").acting_as(&user).await.assert_head().title(name);
    app.get("/tasks/create")
        .acting_as(&user)
        .await
        .assert_head()
        .title(&format!("New task · {name}"));

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/").await.assert_redirect_to_route(sessions::create, ());
}

#[laravel::test]
async fn users_see_only_their_tasks_with_the_soonest_due_first(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (title, due_date) in [
        ("Someday", None),
        ("Later", Some(date(2027, 2, 1))),
        ("Soon", Some(date(2027, 1, 1))),
    ] {
        create!(Task::factory() { user: &user, title, due_date }).await?;
    }

    Task::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("tasks", 3)
        .equals("tasks.0.title", "Soon")
        .equals("tasks.0.due_date", "2027-01-01")
        .equals("tasks.1.title", "Later")
        .equals("tasks.2.title", "Someday");

    Ok(())
}

#[laravel::test]
async fn recently_completed_tasks_are_listed_separately(app: Application) -> laravel::Result<()> {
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

    Task::factory().create().await?.complete().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("tasks", 0)
        .has_count("recentlyCompleted", 1)
        .equals("recentlyCompleted.0.title", "Just now");

    Ok(())
}
