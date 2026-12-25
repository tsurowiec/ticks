use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::http::handlers::home;
use crate::models::{RepeatFrom, RepeatUnit, Task, TaskPolicy, User};

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct TaskForm {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required_if(repeat_from, RepeatFrom::DueDate))]
    due_date: Option<Date>,
    #[validate(url, max_length(2048))]
    link: Option<String>,
    #[validate(max_length(10000))]
    description: Option<String>,
    #[validate(required_with(repeat_unit), between(1, 999))]
    repeat_every: Option<i32>,
    #[validate(required_with(repeat_every))]
    repeat_unit: Option<RepeatUnit>,
    #[validate(
        required_with(repeat_unit),
        prohibited_unless(repeat_unit, [RepeatUnit::Days, RepeatUnit::Weeks, RepeatUnit::Months, RepeatUnit::Years])
    )]
    repeat_from: Option<RepeatFrom>,
    #[validate(
        prohibited_unless(repeat_unit, [RepeatUnit::Days, RepeatUnit::Weeks, RepeatUnit::Months, RepeatUnit::Years]),
        min_value(1)
    )]
    count: Option<i32>,
}

pub async fn create() -> Page {
    inertia::render("tasks/Create", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<TaskForm>,
) -> laravel::Result<Redirect> {
    create!(Task { user: &user, ..form }).await?;

    inertia::flash("toast", "Task added.")?;

    Ok(redirect!(home::show))
}

pub async fn edit(user: Authenticated<User>, task: Task) -> laravel::Result<Page> {
    user.authorize(TaskPolicy::update, &task).await?;

    Ok(inertia::render("tasks/Edit", props! { task }))
}

pub async fn update(user: Authenticated<User>, mut task: Task, request: Request) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::update, &task).await?;

    let form: TaskForm = request.validate().await?;

    let occurrence = if form.repeat_unit.is_some() { task.occurrence } else { 1 };

    if form.count.is_some_and(|count| count < occurrence) {
        invalid!(count => format!("This is already number {occurrence}, so the count can't be lower."));
    }

    update!(task { occurrence, ..form }).await?;

    inertia::flash("toast", "Task updated.")?;

    Ok(redirect!(home::show))
}

pub async fn destroy(user: Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::delete, &task).await?;

    task.delete().await?;

    inertia::flash("toast", "Task deleted.")?;

    Ok(redirect!(home::show))
}
