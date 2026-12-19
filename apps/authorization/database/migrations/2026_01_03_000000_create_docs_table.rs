use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("docs", |table| {
            table.id();
            table.foreign_id("team_id").constrained();
            table.foreign_id("user_id").constrained();
            table.string("title");
            table.text("body");
            table.string("status").default("draft");
            table.string("visibility").default("team");
            table.boolean("locked").default(false);
            table.timestamps();
        })
        .await
}
