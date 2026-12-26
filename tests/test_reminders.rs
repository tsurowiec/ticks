use app::models::{PushSubscription, User};
use app::notifications::TestReminder;
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;
use serde_json::json;

const ENDPOINT: &str = "https://push.example.com/browser";

#[laravel::test]
async fn a_test_reminder_goes_only_to_the_browser_that_asked(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let browser = create!(PushSubscription::factory() { user: &user, endpoint: ENDPOINT }).await?;
    create!(PushSubscription::factory() { user: &user }).await?;
    let notifications = notification::fake();

    app.post("/test-reminders")
        .acting_as(&user)
        .json(json!({ "endpoint": ENDPOINT }))
        .await
        .assert_no_content();

    notifications.assert_sent_times::<TestReminder>(1);
    notifications.assert_sent_to_where::<TestReminder>(&browser, |sent| sent.queued());

    Ok(())
}

#[laravel::test]
async fn users_cannot_send_test_reminders_to_other_users_browsers(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(PushSubscription::factory() { endpoint: ENDPOINT }).await?;
    let notifications = notification::fake();

    app.post("/test-reminders")
        .acting_as(&user)
        .json(json!({ "endpoint": ENDPOINT }))
        .await
        .assert_not_found();

    notifications.assert_nothing_sent();

    Ok(())
}
