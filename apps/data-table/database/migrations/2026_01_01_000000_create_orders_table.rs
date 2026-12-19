use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.string("number").unique();
            table.string("customer");
            table.string("email");
            table.string("status");
            table.integer("total_cents");
            table.string("placed_on");
            table.timestamps();
        })
        .await
}
