use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tenants", |table| {
            table.id();
            table.string("slug").unique();
            table.string("name");
        })
        .await?;

    tx.schema()
        .create("users", |table| {
            table.id();
            table.foreign_id("tenant_id");
            table.string("name");
            table.string("email");
            table.string("password");
            table.remember_token();
            table.timestamps();
            table.unique(["tenant_id", "email"]);
        })
        .await
}
