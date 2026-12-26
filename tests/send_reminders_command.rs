use app::models::{PushSubscription, Task, TaskKind, User};
use app::notifications::{TaskReminder, WebPush};
use laravel::http::client;
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use laravel::time::{Timestamp, today};

/// Subscribe a browser that was last reminded long ago.
async fn subscribe(user: &User, timezone: &str) -> laravel::Result<PushSubscription> {
    create!(PushSubscription::factory() {
        user: user,
        timezone: timezone,
        reminded_at: "2026-01-01T00:00:00Z".parse::<Timestamp>()?,
    })
    .await
}

/// The reminders sent by running the command at this time, as "title: body".
async fn reminders_at(app: &Application, time: &str) -> laravel::Result<Vec<String>> {
    let notifications = notification::fake();

    app.travel_to(time.parse::<Timestamp>()?);
    app.command("reminders:send").await.assert_successful();

    Ok(notifications
        .sent::<TaskReminder>()
        .iter()
        .filter_map(|sent| sent.message::<WebPush>())
        .map(|message| format!("{}: {}", message.title, message.body))
        .collect())
}

#[laravel::test]
async fn tasks_and_countdowns_are_announced_on_schedule(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    subscribe(&user, "Europe/Warsaw").await?;

    create!(Task::factory() { user: &user, title: "Task", due_date: date(2027, 1, 20) }).await?;
    create!(Task::factory() {
        user: &user,
        title: "Countdown",
        kind: TaskKind::Countdown,
        due_date: date(2027, 1, 20),
    })
    .await?;
    create!(Task::factory() { user: &user, title: "Someday" }).await?;
    create!(Task::factory() {
        user: &user,
        title: "Done",
        due_date: date(2027, 1, 20),
        completed_at: laravel::now(),
    })
    .await?;
    create!(Task::factory() { title: "Someone else's", due_date: date(2027, 1, 20) }).await?;

    // Warsaw is an hour ahead of UTC in January...
    for (time, expected) in [
        ("2027-01-13T18:59:00Z", vec![]),
        ("2027-01-13T19:00:00Z", vec!["Countdown: In 7 days"]),
        ("2027-01-13T19:05:00Z", vec![]),
        ("2027-01-19T07:00:00Z", vec![]),
        ("2027-01-19T19:00:00Z", vec!["Task: Tomorrow", "Countdown: Tomorrow"]),
        ("2027-01-20T06:59:00Z", vec![]),
        ("2027-01-20T07:00:00Z", vec!["Task: Today", "Countdown: Today"]),
        ("2027-01-20T07:05:00Z", vec![]),
        ("2027-01-20T19:00:00Z", vec!["Task: Today", "Countdown: Today"]),
        ("2027-01-21T19:00:00Z", vec![]),
    ] {
        assert_eq!(reminders_at(&app, time).await?, expected, "at {time}");
    }

    Ok(())
}

#[laravel::test]
async fn closed_countdowns_are_still_announced_west_of_utc(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    subscribe(&user, "America/Chicago").await?;
    create!(Task::factory() {
        user: &user,
        title: "Countdown",
        kind: TaskKind::Countdown,
        due_date: date(2027, 1, 20),
    })
    .await?;

    app.travel_to("2027-01-21T02:00:00Z".parse::<Timestamp>()?);
    app.command("countdowns:advance").await.assert_successful();

    assert_eq!(reminders_at(&app, "2027-01-21T02:00:00Z").await?, ["Countdown: Today"]);

    Ok(())
}

#[laravel::test]
async fn missed_reminders_are_caught_up_only_on_the_same_day(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    subscribe(&user, "Europe/Warsaw").await?;
    create!(Task::factory() { user: &user, title: "Task", due_date: date(2027, 1, 20) }).await?;

    // Nothing ran on the evening before...
    assert!(reminders_at(&app, "2027-01-20T01:00:00Z").await?.is_empty());
    assert_eq!(reminders_at(&app, "2027-01-20T10:00:00Z").await?, ["Task: Today"]);

    Ok(())
}

#[laravel::test]
async fn reminders_are_encrypted_and_dead_subscriptions_removed(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("push.example.com/*", client::sequence().push(201).push(410));
    let user = User::factory().create().await?;
    subscribe(&user, "UTC").await?;

    app.travel_to("2027-01-20T08:00:00Z".parse::<Timestamp>()?);
    create!(Task::factory() { user: &user, title: "Secret", due_date: today() }).await?;
    app.command("reminders:send").await.assert_successful();

    http.assert_sent(|request| {
        request.has_header("ttl", "57600")
            && request.has_header("content-encoding", "aes128gcm")
            && request
                .header("authorization")
                .is_some_and(|value| value.starts_with("vapid t="))
            && !request.body().windows(6).any(|bytes| bytes == b"Secret")
    });
    app.assert_database_count("push_subscriptions", 1).await;

    app.travel_to("2027-01-20T20:00:00Z".parse::<Timestamp>()?);
    app.command("reminders:send").await.assert_successful();
    app.assert_database_count("push_subscriptions", 0).await;

    Ok(())
}
