//! One person and the database: codes, transactions that fail, and text that both databases keep.

use crate::support::*;

on_both_databases! {
    async fn adding_an_item(app: Application) {
        let ada = user("Ada").await;

        app.visit("/")
            .acting_as(&ada)
            .fill("sku", "NUT-1")
            .fill("name", "Écrou à tête 🔩 日本")
            .fill("quantity", "12")
            .press("Add")
            .assert_see("Added Écrou à tête 🔩 日本.")
            .assert_see_in("@NUT-1", "12")
            .await;

        assert_eq!(Item::query().filter(Item::sku.eq("NUT-1")).first_or_fail().await.expect("the item should be there").quantity, 12);
    }

    /// The insert fails in the database. PostgreSQL then refuses every query of the transaction, which is
    /// the test's own.
    async fn a_code_that_is_taken_leaves_a_working_page(app: Application) {
        let ada = user("Ada").await;
        create!(Item { sku: "NUT-1", name: "Nut", quantity: 5, version: 1 }).await.expect("the item should be created");

        app.visit("/")
            .acting_as(&ada)
            .fill("sku", "NUT-1")
            .fill("name", "Another nut")
            .fill("quantity", "1")
            .press("Add")
            .assert_see("NUT-1 is the code of Nut.")
            .fill("sku", "NUT-2")
            .fill("name", "Another nut")
            .fill("quantity", "1")
            .press("Add")
            .assert_see("Added Another nut.")
            .assert_count("[data-test]", 2)
            .await;
    }

    async fn a_move_that_fails_changes_nothing(app: Application) {
        let ada = user("Ada").await;
        create!(Item { sku: "NUT-1", name: "Nut", quantity: 5, version: 1 }).await.expect("the item should be created");
        create!(Item { sku: "NUT-2", name: "Nut in a box", quantity: 1, version: 1 }).await.expect("the item should be created");

        app.visit("/")
            .acting_as(&ada)
            .fill("[data-test=NUT-1] [name=amount]", "6")
            .fill("[data-test=NUT-1] [name=to]", "NUT-2")
            .click("[data-test=NUT-1] .move")
            .assert_see("There isn't enough to move.")
            .assert_see_in("[data-test=NUT-1] .quantity", "5")
            .assert_see_in("[data-test=NUT-2] .quantity", "1")
            .fill("[data-test=NUT-1] [name=amount]", "4")
            .fill("[data-test=NUT-1] [name=to]", "NUT-2")
            .click("[data-test=NUT-1] .move")
            .assert_see("Moved 4 to NUT-2.")
            .assert_see_in("[data-test=NUT-1] .quantity", "1")
            .assert_see_in("[data-test=NUT-2] .quantity", "5")
            .await;
    }

    /// Every test here adds this code, at the same time as the others, and none sees another's.
    async fn another_tests_items_arent_there(app: Application) {
        let ada = user("Ada").await;
        create!(Item { sku: "NUT-1", name: "Nut", quantity: 1, version: 1 }).await.expect("the item should be created");

        app.visit("/").acting_as(&ada).assert_count("[data-test]", 1).assert_see_in("@NUT-1", "Nut").await;
    }
}
