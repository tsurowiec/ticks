use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::{Dates, civil::Date, today};
use laravel::validation::invalid;

use crate::ai::agents::EmojiPicker;
use crate::http::handlers::home;
use crate::models::{RepeatFrom, RepeatUnit, Task, TaskKind, TaskPolicy, User};

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct TaskForm {
    #[serde(default)]
    kind: TaskKind,
    #[validate(required, max_length(255))]
    title: String,
    #[validate(
        required_if(repeat_from, RepeatFrom::DueDate),
        required_if(kind, TaskKind::Countdown)
    )]
    due_date: Option<Date>,
    #[validate(
        prohibited_unless(kind, TaskKind::Countdown),
        prohibited_unless(repeat_unit, [RepeatUnit::Days, RepeatUnit::Weeks, RepeatUnit::Months, RepeatUnit::Years]),
        before_or_equal(due_date)
    )]
    base_date: Option<Date>,
    #[validate(url, max_length(2048))]
    link: Option<String>,
    #[validate(max_length(10000))]
    description: Option<String>,
    #[validate(required_with(repeat_unit), between(1, 999))]
    repeat_every: Option<i32>,
    #[validate(required_with(repeat_every))]
    repeat_unit: Option<RepeatUnit>,
    #[validate(
        prohibited_if(kind, TaskKind::Countdown),
        prohibited_unless(repeat_unit, [RepeatUnit::Days, RepeatUnit::Weeks, RepeatUnit::Months, RepeatUnit::Years])
    )]
    repeat_from: Option<RepeatFrom>,
    #[validate(
        prohibited_unless(repeat_unit, [RepeatUnit::Days, RepeatUnit::Weeks, RepeatUnit::Months, RepeatUnit::Years]),
        min_value(1)
    )]
    count: Option<i32>,
    #[serde(default)]
    is_muted: bool,
}

impl TaskForm {
    fn check_kind(&self) -> laravel::Result<()> {
        match self.kind {
            TaskKind::Task if self.repeat_unit.is_some() && self.repeat_from.is_none() => {
                invalid!(repeat_from => "Choose how to calculate the next due date.");
            }
            // The server's day is UTC, so today may still be yesterday for the user...
            TaskKind::Countdown if self.due_date.is_some_and(|date| date < today().minus(1.day())) => {
                invalid!(due_date => "The due date has already passed.");
            }
            _ => Ok(()),
        }
    }
}

pub async fn create() -> Page {
    inertia::render("tasks/Create", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(mut form): Valid<TaskForm>,
) -> laravel::Result<Redirect> {
    form.check_kind()?;
    form.title = EmojiPicker::add_to(form.title).await;

    let task = create!(Task { user: &user, ..form }).await?;

    inertia::flash("toast", format!("{} added.", task.kind.label()))?;

    Ok(redirect!(home::show))
}

pub async fn edit(user: Authenticated<User>, task: Task) -> laravel::Result<Page> {
    user.authorize(TaskPolicy::update, &task).await?;

    Ok(inertia::render("tasks/Edit", props! { task }))
}

pub async fn update(user: Authenticated<User>, mut task: Task, request: Request) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::update, &task).await?;

    let mut form: TaskForm = request.validate().await?;
    form.check_kind()?;

    let occurrence = if form.repeat_unit.is_some() { task.occurrence } else { 1 };

    if form.count.is_some_and(|count| count < occurrence) {
        invalid!(count => format!("This is already number {occurrence}, so the count can't be lower."));
    }

    form.title = EmojiPicker::add_to(form.title).await;

    update!(task { occurrence, ..form }).await?;

    inertia::flash("toast", format!("{} updated.", task.kind.label()))?;

    Ok(redirect!(home::show))
}

pub async fn destroy(user: Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::delete, &task).await?;

    let label = task.kind.label();
    task.delete().await?;

    inertia::flash("toast", format!("{label} deleted."))?;

    Ok(redirect!(home::show))
}
