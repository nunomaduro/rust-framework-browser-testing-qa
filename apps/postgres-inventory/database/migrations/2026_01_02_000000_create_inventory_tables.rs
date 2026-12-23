use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.string("password");
            table.remember_token();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("items", |table| {
            table.id();
            table.string("sku").unique();
            table.string("name");
            table.integer("quantity");
            table.integer("version").default(1);
            table.string("edited_by").nullable();
        })
        .await
}
