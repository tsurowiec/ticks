use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            table.string("kind").default("task");
            table.date("base_date").nullable();
        })
        .await
}
