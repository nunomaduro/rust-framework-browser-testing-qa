use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.string("title").unique();
            table.string("priority");
            table.boolean("done").default(false);
            table.timestamps();
        })
        .await
}
