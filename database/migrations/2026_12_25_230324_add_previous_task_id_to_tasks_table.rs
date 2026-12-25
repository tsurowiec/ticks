use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            table
                .foreign_id("previous_task_id")
                .nullable()
                .index()
                .references("tasks")
                .null_on_delete();
        })
        .await?;

    // Occurrences created before this column existed were inserted right as the previous one was completed...
    db::query!(
        tx,
        "UPDATE tasks SET previous_task_id = previous.id
        FROM tasks AS previous
        WHERE previous.user_id = tasks.user_id
            AND previous.title = tasks.title
            AND previous.occurrence + 1 = tasks.occurrence
            AND tasks.created_at >= previous.completed_at
            AND tasks.created_at < previous.completed_at + INTERVAL '1 second'"
    )
    .update()
    .await?;

    Ok(())
}
