use app::http::handlers::sessions;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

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
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/").await.assert_redirect_to_route(sessions::create, ());
}
