//! Two people on one item, whose requests share the test's transaction.

use crate::support::*;

on_both_databases! {
    async fn the_second_of_two_edits_is_refused(app: Application) {
        let (ada, grace) = (user("Ada").await, user("Grace").await);
        let item = create!(Item { sku: "NUT-1", name: "Nut", quantity: 5, version: 1 }).await.expect("the item should be created");
        let url = format!("/items/{}/edit", item.id);
        let ada = app.visit(&url).acting_as(&ada).await;
        let grace = app.visit(&url).acting_as(&grace).await;

        grace.fill("name", "Hex nut").press("Save").assert_see("Saved.").await;
        ada.fill("name", "Square nut")
            .press("Save")
            .assert_see("Grace changed this item while you were editing it.")
            .assert_value("name", "Hex nut")
            .fill("name", "Square nut")
            .press("Save")
            .assert_see("Saved.")
            .await;
        grace.refresh().assert_see_in("@NUT-1", "Square nut").assert_see_in("#user", "Grace").await;
    }

    /// Both requests run in the test's one transaction, so they take turns instead of waiting for a lock.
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
}
