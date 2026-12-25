use laravel::ai::Agent;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::{Dates, civil::Date, today};
use laravel::validation::invalid;

use crate::ai::agents::TaskDrafter;
use crate::http::handlers::tasks;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct TaskNote {
    #[validate(required, max_length(2000))]
    text: String,
    /// The date on the user's device, which can differ from the server's.
    #[validate(required)]
    today: Date,
}

pub async fn create() -> Page {
    inertia::render("task-drafts/Create", props! {})
}

pub async fn store(user: Authenticated<User>, Valid(note): Valid<TaskNote>) -> laravel::Result<Redirect> {
    if note.today < today().minus(1.day()) || note.today > today().plus(1.day()) {
        invalid!(text => "Check the date on your device, it seems to be wrong.");
    }

    if rate_limit::attempt(&format!("task-drafts:{}", user.id), Limit::per_minute(10))
        .await?
        .is_err()
    {
        invalid!(text => "Too many drafts. Try again in a minute.");
    }

    let prompt = format!(
        "Today is {}.\n\nNote:\n{}",
        note.today.format("%A, %Y-%m-%d"),
        note.text
    );

    match TaskDrafter.prompt(prompt).await {
        Ok(response) => inertia::flash("draft", response.output.with_real_dates())?,
        Err(error) => {
            laravel::report(error);
            invalid!(text => "Couldn't create a draft. Try again, or add the task by hand.");
        }
    }

    Ok(redirect!(tasks::create))
}
