use laravel::console::{Console, command};

use crate::models::Task;

/// Replace countdowns whose date has passed with their next occurrence.
#[command("countdowns:advance")]
async fn advance_countdowns(console: &mut Console) -> laravel::Result<()> {
    let passed = Task::advance_countdowns().await?;

    console.success(format!("{passed} passed countdowns closed."));

    Ok(())
}
