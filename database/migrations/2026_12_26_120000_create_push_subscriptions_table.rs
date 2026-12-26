use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("push_subscriptions", |table| {
            table.id();
            table.foreign_id("user_id").index().constrained().cascade_on_delete();
            table.string("endpoint").length(2048).unique();
            table.string("p256dh");
            table.string("auth");
            table.string("timezone");
            table.timestamp("reminded_at");
            table.timestamps();
        })
        .await
}
