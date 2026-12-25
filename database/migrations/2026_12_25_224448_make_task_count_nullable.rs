use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            table.integer("count").nullable().change();
        })
        .await?;

    db::query!(tx, "UPDATE tasks SET count = NULL WHERE repeat_unit IS NULL")
        .update()
        .await?;

    Ok(())
}
