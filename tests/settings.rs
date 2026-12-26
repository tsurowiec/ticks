use app::http::handlers::{sessions, settings};
use app::models::User;
use laravel::hash;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_see_their_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_see_settings_or_change_a_password(app: Application) {
    app.get("/settings")
        .await
        .assert_redirect_to_route(sessions::create, ());

    app.put("/password")
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to_route(sessions::create, ());
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to_route(settings::show, ())
        .assert_authenticated_as(&user);

    let user = User::find_or_fail(user.id).await?;

    assert!(hash::check("new-password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn invalid_password_changes_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (current, password, confirmation, field) in [
        ("wrong-password", "new-password", "new-password", "current_password"),
        ("password", "new-password", "other-password", "password"),
        ("password", "short", "short", "password"),
    ] {
        app.put("/password")
            .acting_as(&user)
            .form([
                ("current_password", current),
                ("password", password),
                ("password_confirmation", confirmation),
            ])
            .await
            .assert_invalid(&[field]);
    }

    let user = User::find_or_fail(user.id).await?;

    assert!(hash::check("password", &user.password).await);

    Ok(())
}
