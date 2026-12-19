use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.foreign_id("team_id").constrained();
            table.string("name");
            table.string("email").unique();
            table.string("password");
            table.string("role").default("viewer");
            table.boolean("suspended").default(false);
            table.remember_token();
            table.timestamps();
        })
        .await
}
