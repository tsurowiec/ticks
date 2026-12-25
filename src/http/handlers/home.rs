use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Dates;

use crate::models::{Task, TaskKind, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tasks = Task::query()
        .filter(Task::user_id.eq(user.id) & Task::completed_at.is_null())
        .order_by(Task::due_date)
        .order_by(Task::id)
        .get()
        .await?;

    // The page narrows these to today in the user's own timezone...
    let recently_completed = Task::query()
        .filter(
            Task::user_id.eq(user.id)
                & Task::kind.eq(TaskKind::Task)
                & Task::completed_at.ge(laravel::now().minus(25.hours())),
        )
        .order_by(Task::completed_at.desc())
        .order_by(Task::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Home",
        props! { tasks, recentlyCompleted => recently_completed },
    ))
}
