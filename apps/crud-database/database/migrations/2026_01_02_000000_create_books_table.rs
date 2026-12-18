use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("books", |table| {
            table.id();
            table.foreign_id("author_id").constrained().cascade_on_delete();
            table.string("title").unique();
            table.string("genre");
            table.integer("year");
            table.integer("pages");
            table.boolean("available").default(true);
            table.timestamps();
        })
        .await
}
