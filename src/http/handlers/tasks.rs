use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::Sometimes;

use crate::http::handlers::home;
use crate::models::{RepeatFrom, RepeatUnit, Task, User};

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct NewTask {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required_if(repeat_from, RepeatFrom::DueDate))]
    due_date: Option<Date>,
    #[validate(url, max_length(2048))]
    link: Option<String>,
    #[validate(max_length(10000))]
    description: Option<String>,
    #[validate(required_with(repeat_unit), min_value(1))]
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
    count: Sometimes<i32>,
}

pub async fn create() -> Page {
    inertia::render("tasks/Create", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewTask>,
) -> laravel::Result<Redirect> {
    create!(Task { user: &user, ..input }).await?;

    inertia::flash("toast", "Task added.")?;

    Ok(redirect!(home::show))
}
