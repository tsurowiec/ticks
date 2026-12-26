use app::ai::agents::{EmojiPicker, PickedEmoji};
use app::http::handlers::{home, sessions};
use app::models::{RepeatFrom, RepeatUnit, Task, TaskKind, User};
use laravel::ai::{Agent, Reply};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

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
    assert_eq!(task.count, Some(3));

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
    assert_eq!(task.count, None);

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
        .assert_invalid(&["title", "due_date", "link", "repeat_every", "count"]);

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

#[laravel::test]
async fn users_can_open_their_task_for_editing(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    let user = User::find_or_fail(task.user_id).await?;

    app.get(format!("/tasks/{}/edit", task.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("tasks/Edit")
        .equals("task.title", task.title.as_str());

    Ok(())
}

#[laravel::test]
async fn users_can_stop_a_task_from_repeating(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() {
        user: &user,
        repeat_every: 2,
        repeat_unit: RepeatUnit::Weeks,
        repeat_from: RepeatFrom::CompletedDate,
        count: 3,
    })
    .await?;

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .form([("title", "Renamed"), ("repeat_unit", "")])
        .await
        .assert_redirect_to_route(home::show, ());

    let task = Task::find_or_fail(task.id).await?;

    assert_eq!(task.title, "Renamed");
    assert_eq!(task.repeat_every, None);
    assert_eq!(task.repeat_unit, None);
    assert_eq!(task.repeat_from, None);
    assert_eq!(task.count, None);

    Ok(())
}

#[laravel::test]
async fn edits_are_validated(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    let user = User::find_or_fail(task.user_id).await?;

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .form([("title", "")])
        .await
        .assert_invalid(&["title"]);

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_task(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    let user = User::find_or_fail(task.user_id).await?;

    app.delete(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .await
        .assert_redirect_to_route(home::show, ());

    app.assert_model_missing(&task).await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_touch_someone_elses_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = Task::factory().create().await?;

    app.get(format!("/tasks/{}/edit", task.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .form([("title", "Mine now")])
        .await
        .assert_not_found();

    app.delete(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    assert_eq!(Task::find_or_fail(task.id).await?.title, task.title);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_change_tasks(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.put(format!("/tasks/{}", task.id))
        .form([("title", "Hello")])
        .await
        .assert_redirect_to_route(sessions::create, ());

    app.delete(format!("/tasks/{}", task.id))
        .await
        .assert_redirect_to_route(sessions::create, ());

    app.assert_model_exists(&task).await;

    Ok(())
}

#[laravel::test]
async fn the_count_cannot_drop_below_the_current_occurrence(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() {
        user: &user,
        repeat_every: 1,
        repeat_unit: RepeatUnit::Days,
        repeat_from: RepeatFrom::CompletedDate,
        count: 4,
        occurrence: 3,
    })
    .await?;

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .form([
            ("title", "Stretch"),
            ("repeat_every", "1"),
            ("repeat_unit", "days"),
            ("repeat_from", "completed_date"),
            ("count", "2"),
        ])
        .await
        .assert_invalid(&["count"]);

    Ok(())
}

#[laravel::test]
async fn users_can_add_a_countdown(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .form([("kind", "countdown"), ("title", "Holiday"), ("due_date", "2027-07-01")])
        .await
        .assert_redirect_to_route(home::show, ());

    let task = Task::query().first_or_fail().await?;

    assert_eq!(task.kind, TaskKind::Countdown);

    Ok(())
}

#[laravel::test]
async fn countdowns_need_a_due_date_that_has_not_passed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for due_date in ["", "2020-01-01"] {
        app.post("/tasks")
            .acting_as(&user)
            .form([("kind", "countdown"), ("title", "Holiday"), ("due_date", due_date)])
            .await
            .assert_invalid(&["due_date"]);
    }

    Ok(())
}

#[laravel::test]
async fn repeating_tasks_need_to_know_where_to_repeat_from(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .form([("title", "Stretch"), ("repeat_every", "1"), ("repeat_unit", "days")])
        .await
        .assert_invalid(&["repeat_from"]);

    Ok(())
}

#[laravel::test]
async fn a_countdown_can_repeat_from_a_base_date(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.travel_to("2026-12-26T12:00:00Z".parse::<laravel::time::Timestamp>()?);

    app.post("/tasks")
        .acting_as(&user)
        .form([
            ("kind", "countdown"),
            ("title", "Birthday"),
            ("due_date", "2027-03-27"),
            ("base_date", "1977-03-27"),
            ("repeat_every", "1"),
            ("repeat_unit", "years"),
            ("count", ""),
        ])
        .await
        .assert_redirect_to_route(home::show, ());

    let task = Task::query().first_or_fail().await?;

    assert_eq!(task.base_date, Some("1977-03-27".parse()?));
    assert_eq!(task.repeat_unit, Some(RepeatUnit::Years));

    Ok(())
}

#[laravel::test]
async fn a_base_date_needs_a_repeating_countdown_due_after_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (kind, repeat_unit, base_date) in [
        ("task", "years", "1977-03-27"),
        ("countdown", "", "1977-03-27"),
        ("countdown", "years", "2099-03-28"),
    ] {
        app.post("/tasks")
            .acting_as(&user)
            .form([
                ("kind", kind),
                ("title", "Birthday"),
                ("due_date", "2099-03-27"),
                ("base_date", base_date),
                ("repeat_every", "1"),
                ("repeat_unit", repeat_unit),
            ])
            .await
            .assert_invalid(&["base_date"]);
    }

    Ok(())
}

#[laravel::test]
async fn titles_without_an_emoji_get_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let fake = EmojiPicker::fake()
        .reply_with(|_| PickedEmoji { emoji: "🥛".into() })
        .prevent_stray_prompts();

    app.post("/tasks")
        .acting_as(&user)
        .form([("title", "Buy milk")])
        .await
        .assert_redirect_to_route(home::show, ());

    let task = Task::query().first_or_fail().await?;
    assert_eq!(task.title, "🥛 Buy milk");

    app.put(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .form([("title", "2 bottles of milk")])
        .await
        .assert_redirect_to_route(home::show, ());

    assert_eq!(Task::find_or_fail(task.id).await?.title, "🥛 2 bottles of milk");

    fake.assert_prompted(|prompt| prompt.text().contains("Buy milk"));
    fake.assert_prompted_times(2);

    Ok(())
}

#[laravel::test]
async fn titles_that_start_with_an_emoji_are_kept(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() { user: &user }).await?;
    let fake = EmojiPicker::fake().prevent_stray_prompts();

    for title in ["🪴 Podlać kwiaty", "❤️ Anniversary", "🇵🇱 Trip", "1️⃣ First", "👩🏽‍💻 Work"]
    {
        app.put(format!("/tasks/{}", task.id))
            .acting_as(&user)
            .form([("title", title)])
            .await
            .assert_redirect_to_route(home::show, ());

        assert_eq!(Task::find_or_fail(task.id).await?.title, title);
    }

    fake.assert_not_prompted();

    Ok(())
}

#[laravel::test]
async fn tasks_are_saved_without_an_emoji_when_none_can_be_picked(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() { user: &user }).await?;
    let long_title = "a".repeat(255);

    for (title, replies) in [
        ("Buy milk", vec![Reply::text("Sorry, no."), Reply::text("Still no.")]),
        ("Buy milk", vec![Reply::output(PickedEmoji { emoji: "milk".into() })]),
        (&long_title, vec![Reply::output(PickedEmoji { emoji: "🥛".into() })]),
    ] {
        let _fake = EmojiPicker::fake().script(replies).prevent_stray_prompts();

        app.put(format!("/tasks/{}", task.id))
            .acting_as(&user)
            .form([("title", title)])
            .await
            .assert_redirect_to_route(home::show, ());

        assert_eq!(Task::find_or_fail(task.id).await?.title, title);
    }

    Ok(())
}

#[laravel::test]
async fn tasks_can_be_muted_and_stay_muted_when_they_repeat(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task::factory() {
        user: &user,
        title: "🪴 Water the plants",
        repeat_every: 1,
        repeat_unit: RepeatUnit::Weeks,
        repeat_from: RepeatFrom::CompletedDate,
    })
    .await?;

    for is_muted in [true, false, true] {
        app.put(format!("/tasks/{}", task.id))
            .acting_as(&user)
            .json(json!({
                "title": task.title,
                "repeat_every": 1,
                "repeat_unit": "weeks",
                "repeat_from": "completed_date",
                "is_muted": is_muted,
            }))
            .await
            .assert_redirect_to_route(home::show, ());

        assert_eq!(Task::find_or_fail(task.id).await?.is_muted, is_muted);
    }

    let next = Task::find_or_fail(task.id).await?.complete().await?;

    assert!(next.is_some_and(|next| next.is_muted));

    Ok(())
}
