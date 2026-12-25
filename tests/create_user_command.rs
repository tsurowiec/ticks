use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn it_creates_a_user_who_can_log_in(app: Application) -> laravel::Result<()> {
    app.command("user:create")
        .expects_question("Name", "Taylor")
        .expects_question("Email address", "Taylor@Example.com")
        .expects_password("Password", "secret-password")
        .await
        .assert_successful();

    let user = User::query()
        .filter(User::email.eq("taylor@example.com"))
        .first_or_fail()
        .await?;

    assert_eq!(user.name, "Taylor");

    app.post("/login")
        .form([("email", "taylor@example.com"), ("password", "secret-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn it_rejects_a_taken_email_and_a_short_password(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@example.com" }).await?;

    app.command("user:create")
        .expects_question("Name", "Taylor")
        .expects_question("Email address", "taylor@example.com")
        .expects_password("Password", "short")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("email")
        .assert_error_output_contains("password");

    app.assert_database_count("users", 1).await;

    Ok(())
}
