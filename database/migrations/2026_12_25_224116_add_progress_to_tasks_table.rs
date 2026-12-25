use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            table.integer("occurrence").default(1);
            table.timestamp("completed_at").nullable();
        })
        .await
}
