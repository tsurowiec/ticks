use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.foreign_id("user_id").index().constrained().cascade_on_delete();
            table.string("title");
            table.date("due_date").nullable();
            table.string("link").length(2048).nullable();
            table.text("description").nullable();
            table.integer("repeat_every").nullable();
            table.string("repeat_unit").nullable();
            table.integer("count").default(1);
            table.timestamps();
        })
        .await
}
