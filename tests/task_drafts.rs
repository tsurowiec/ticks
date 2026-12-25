use app::ai::agents::{TaskDraft, TaskDrafter};
use app::http::handlers::{sessions, tasks};
use app::models::{RepeatFrom, RepeatUnit, User};
use laravel::ai::{Agent, Reply};
use laravel::testing::prelude::*;
use laravel::time::{Dates, today};

#[laravel::test]
async fn guests_cannot_draft_tasks(app: Application) {
    let fake = TaskDrafter::fake().prevent_stray_prompts();

    app.get("/task-drafts/create")
        .await
        .assert_redirect_to_route(sessions::create, ());

    app.post("/task-drafts")
        .form([("text", "Buy milk"), ("today", &today().to_string())])
        .await
        .assert_redirect_to_route(sessions::create, ());

    fake.assert_not_prompted();
}

#[laravel::test]
async fn users_can_see_the_magic_add_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/task-drafts/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("task-drafts/Create");

    Ok(())
}

#[laravel::test]
async fn a_note_becomes_a_draft_without_saving_a_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let fake = TaskDrafter::fake()
        .reply(TaskDraft {
            title: "🪴 Podlać kwiaty".into(),
            due_date: Some("2027-01-04".into()),
            base_date: Some("2027-02-30".into()),
            repeat_every: Some(2),
            repeat_unit: Some(RepeatUnit::Weeks),
            repeat_from: Some(RepeatFrom::DueDate),
            ..TaskDraft::default()
        })
        .prevent_stray_prompts();

    app.post("/task-drafts")
        .acting_as(&user)
        .form([
            ("text", "Podlać kwiaty co dwa tygodnie od poniedziałku"),
            ("today", &today().to_string()),
        ])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("tasks/Create")
        .flash("draft.title", "🪴 Podlać kwiaty")
        .flash("draft.due_date", "2027-01-04")
        .flash("draft.base_date", json!(null))
        .flash("draft.repeat_every", 2)
        .flash("draft.repeat_unit", "weeks")
        .flash("draft.repeat_from", "due_date");

    fake.assert_prompted(|prompt| {
        prompt.text().contains("co dwa tygodnie") && prompt.text().contains(&today().format("%A, %Y-%m-%d").to_string())
    });

    app.assert_database_count("tasks", 0).await;

    Ok(())
}

#[laravel::test]
async fn an_unusable_reply_keeps_the_user_on_the_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _fake = TaskDrafter::fake()
        .script([Reply::text("Sorry, no."), Reply::text("Still no.")])
        .prevent_stray_prompts();

    app.post("/task-drafts")
        .from("/task-drafts/create")
        .acting_as(&user)
        .form([("text", "Buy milk"), ("today", &today().to_string())])
        .await
        .assert_redirect_back_with_errors(&["text"]);

    Ok(())
}

#[laravel::test]
async fn invalid_notes_never_reach_claude(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let fake = TaskDrafter::fake().prevent_stray_prompts();
    let today = today().to_string();

    for (text, today, field) in [
        ("", today.as_str(), "text"),
        (&"a".repeat(2001), &today, "text"),
        ("Buy milk", "", "today"),
        ("Buy milk", "2020-01-01", "text"),
    ] {
        app.post("/task-drafts")
            .acting_as(&user)
            .form([("text", text), ("today", today)])
            .await
            .assert_invalid(&[field]);
    }

    fake.assert_not_prompted();

    Ok(())
}

#[laravel::test]
async fn drafts_are_limited_per_minute(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let today = today().to_string();
    let fake = TaskDrafter::fake().reply_with(|_| TaskDraft {
        title: "Buy milk".into(),
        ..TaskDraft::default()
    });

    for _ in 0..10 {
        app.post("/task-drafts")
            .acting_as(&user)
            .form([("text", "Buy milk"), ("today", &today)])
            .await
            .assert_redirect_to_route(tasks::create, ());
    }

    app.post("/task-drafts")
        .acting_as(&user)
        .form([("text", "Buy milk"), ("today", &today)])
        .await
        .assert_invalid_messages(&[("text", "Too many drafts")]);

    fake.assert_prompted_times(10);

    Ok(())
}
