use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name").unique();
            table.string("team");
            table.string("password");
            table.remember_token();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("messages", |table| {
            table.id();
            table.string("room");
            table.string("author");
            table.string("body");
        })
        .await
}
