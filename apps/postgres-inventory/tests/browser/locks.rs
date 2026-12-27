//! Two people on one item, each with a connection of their own. Nothing rolls these tests back, so they
//! share the database itself and run one at a time on each server.

use laravel::db;
use tokio::sync::{Mutex, MutexGuard};

use crate::support::*;

fn postgres() -> Application {
    app::testing::create_committing(&app::testing::postgres_url())
}

fn mysql() -> Application {
    app::testing::create_committing(&app::testing::mysql_url())
}

/// Empty the database, and keep the other tests out of it until the guard drops.
async fn turn(app: &Application, database: &'static Mutex<()>) -> MutexGuard<'static, ()> {
    let turn = database.lock().await;
    app.command("migrate:fresh").await.assert_successful();

    turn
}

static POSTGRES: Mutex<()> = Mutex::const_new(());
static MYSQL: Mutex<()> = Mutex::const_new(());

#[laravel::test(app = postgres)]
async fn two_people_take_the_last_one_on_postgres(app: Application) {
    let _turn = turn(&app, &POSTGRES).await;
    two_people_take_the_last_one(app).await;
}

#[laravel::test(app = mysql)]
async fn two_people_take_the_last_one_on_mysql(app: Application) {
    let _turn = turn(&app, &MYSQL).await;
    two_people_take_the_last_one(app).await;
}

async fn two_people_take_the_last_one(app: Application) {
    let (ada, grace) = (user("Ada").await, user("Grace").await);
    create!(Item { sku: "NUT-1", name: "Nut", quantity: 1, version: 1 }).await.expect("the item should be created");
    let ada = app.visit("/").acting_as(&ada).await;
    let grace = app.visit("/").acting_as(&grace).await;

    tokio::join!(
        async { ada.press("Take one").assert_present("#status").await },
        async { grace.press("Take one").assert_present("#status").await },
    );

    let mut seen = [ada.text("#status").await, grace.text("#status").await];
    seen.sort();
    assert_eq!(seen, ["Taken. 0 left.", "There are none left."]);
    assert_eq!(Item::query().filter(Item::sku.eq("NUT-1")).first_or_fail().await.expect("the item should be there").quantity, 0);
}

#[laravel::test(app = postgres)]
async fn a_page_works_around_a_lock_on_postgres(app: Application) {
    let _turn = turn(&app, &POSTGRES).await;
    a_page_works_around_a_lock(app).await;
}

#[laravel::test(app = mysql)]
async fn a_page_works_around_a_lock_on_mysql(app: Application) {
    let _turn = turn(&app, &MYSQL).await;
    a_page_works_around_a_lock(app).await;
}

/// The test holds the item in a transaction of its own while the browser asks for it.
async fn a_page_works_around_a_lock(app: Application) {
    let ada = user("Ada").await;
    let nut = create!(Item { sku: "NUT-1", name: "Nut", quantity: 3, version: 1 }).await.expect("the item should be created");
    let page = app.visit("/").acting_as(&ada).press("Count").assert_see("There are 3 of Nut.").await;

    db::transaction(async |_| {
        let mut held = Item::query().filter(Item::id.eq(nut.id)).lock_for_update().first_or_fail().await?;
        laravel::model::update!(held { quantity: 2 }).await?;
        // The change isn't committed, so the page shows the old quantity, and can't lock the item...
        page.press("Count")
            .assert_see("Someone else is changing this item.")
            .assert_see_in("[data-test=NUT-1] .quantity", "3")
            .await;

        Ok(())
    })
    .await
    .expect("the test's transaction should commit");

    page.press("Count").assert_see("There are 2 of Nut.").await;
}
