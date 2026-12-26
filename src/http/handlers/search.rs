use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Task, User};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tasks = Task::open_for(&user).await?;
    let recently_completed = Task::recently_completed_for(&user).await?;

    Ok(inertia::render(
        "Search",
        props! { tasks, recentlyCompleted => recently_completed },
    ))
}
