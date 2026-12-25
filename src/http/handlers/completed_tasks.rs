use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::home;
use crate::models::{Task, TaskPolicy, User};

pub async fn store(user: Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::complete, &task).await?;

    let toast = match task.complete().await? {
        Some(Task {
            occurrence,
            count: Some(count),
            ..
        }) => {
            format!("Task completed. Next one is {occurrence}/{count}.")
        }
        Some(_) => "Task completed. Next one added.".to_owned(),
        None => "Task completed.".to_owned(),
    };

    inertia::flash("toast", toast)?;

    Ok(redirect!(home::show))
}

pub async fn destroy(user: Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::complete, &task).await?;

    let toast = if task.completed_at.is_none() {
        "Task is already open."
    } else if task.reopen().await? {
        "Task reopened."
    } else {
        "Reopen the next one first."
    };

    inertia::flash("toast", toast)?;

    Ok(redirect!(home::show))
}
