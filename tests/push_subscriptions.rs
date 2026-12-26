use app::http::handlers::sessions;
use app::models::{PushSubscription, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

const ENDPOINT: &str = "https://push.example.com/browser";

#[laravel::test]
async fn a_browser_can_subscribe_and_later_change_its_timezone(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (time, timezone) in [
        ("2027-01-10T12:00:00Z", "Europe/Warsaw"),
        ("2027-01-11T12:00:00Z", "Asia/Tokyo"),
    ] {
        app.travel_to(time.parse::<Timestamp>()?);
        app.post("/push-subscriptions")
            .acting_as(&user)
            .json(json!({ "endpoint": ENDPOINT, "p256dh": "key", "auth": "secret", "timezone": timezone }))
            .await
            .assert_no_content();
    }

    app.assert_database_count("push_subscriptions", 1).await;
    let subscription = PushSubscription::query().first_or_fail().await?;

    assert_eq!(subscription.user_id, user.id);
    assert_eq!(subscription.timezone, "Asia/Tokyo");
    // Visiting again must not skip a reminder that is still waiting...
    assert_eq!(subscription.reminded_at, "2027-01-10T12:00:00Z".parse::<Timestamp>()?);

    Ok(())
}

#[laravel::test]
async fn invalid_subscriptions_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (endpoint, timezone, field) in [
        ("http://push.example.com/browser", "Europe/Warsaw", "endpoint"),
        (ENDPOINT, "Mars/Olympus", "timezone"),
    ] {
        app.post("/push-subscriptions")
            .acting_as(&user)
            .json(json!({ "endpoint": endpoint, "p256dh": "key", "auth": "secret", "timezone": timezone }))
            .await
            .assert_invalid(&[field]);
    }

    app.assert_database_count("push_subscriptions", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_can_only_unsubscribe_their_own_browsers(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(PushSubscription::factory() { user: &user, endpoint: ENDPOINT }).await?;

    for (acting, remaining) in [(&other, 1), (&user, 0)] {
        app.delete("/push-subscriptions")
            .acting_as(acting)
            .json(json!({ "endpoint": ENDPOINT }))
            .await
            .assert_no_content();
        app.assert_database_count("push_subscriptions", remaining).await;
    }

    Ok(())
}

#[laravel::test]
async fn guests_cannot_subscribe(app: Application) {
    app.post("/push-subscriptions")
        .await
        .assert_redirect_to_route(sessions::create, ());
}
