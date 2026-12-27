//! Bulk actions on the selected rows, through one form whose checkboxes sit in the table.

use crate::support::*;
use app::models::Order;

#[laravel::test]
async fn shipping_two_orders(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("[data-test=row-A-1001] .row-select")
        .check("[data-test=row-A-1004] .row-select")
        .press("Mark as shipped")
        .assert_path_is("/orders")
        .assert_see_in("#flash", "Marked 2 orders as shipped.")
        .assert_selected("[data-test=row-A-1001] .status-select", "shipped")
        .assert_selected("[data-test=row-A-1004] .status-select", "shipped")
        .assert_missing("#bulk")
        .await;
}

#[laravel::test]
async fn shipping_one_order_uses_the_singular(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("[data-test=row-A-1001] .row-select")
        .press("Mark as shipped")
        .assert_see_in("#flash", "Marked 1 order as shipped.")
        .await;
}

#[laravel::test]
async fn shipping_skips_cancelled_orders(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("[data-test=row-A-1001] .row-select")
        .check("[data-test=row-A-1003] .row-select")
        .check("[data-test=row-A-1007] .row-select")
        .press("Mark as shipped")
        .assert_see_in("#flash", "Marked 1 order as shipped. Skipped 2 orders already cancelled.")
        .await;

    assert_eq!(Order::find(3).await.expect("the order should load").expect("the order exists").status, "cancelled");
    assert_eq!(Order::find(1).await.expect("the order should load").expect("the order exists").status, "shipped");
}

#[laravel::test]
async fn cancelling_skips_shipped_orders(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("[data-test=row-A-1002] .row-select")
        .check("[data-test=row-A-1004] .row-select")
        .press("Cancel orders")
        .assert_see_in("#flash", "Marked 1 order as cancelled. Skipped 1 order already shipped.")
        .await;

    assert_eq!(Order::find(2).await.expect("the order should load").expect("the order exists").status, "shipped");
    assert_eq!(Order::find(4).await.expect("the order should load").expect("the order exists").status, "cancelled");
}

#[laravel::test]
async fn shipping_the_whole_page(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("#select-all")
        .press("Mark as shipped")
        .assert_see_in("#flash", "Marked 8 orders as shipped. Skipped 2 orders already cancelled.")
        .select("status", "shipped")
        .assert_see_in("#count", "14 orders")
        .await;
}

#[laravel::test]
async fn bulk_actions_keep_the_filters_and_sort(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders?status=paid&sort=total&dir=desc")
        .check("#select-all")
        .press("Mark as shipped")
        .assert_query_string_has("status", "paid")
        .assert_query_string_has("sort", "total")
        .assert_see_in("#count", "0 orders")
        .await;
}

#[laravel::test]
async fn a_forged_empty_selection_is_refused(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("[data-test=row-A-1001] .row-select")
        .execute("document.querySelectorAll('.row-select').forEach((box) => box.removeAttribute('name'))")
        .press("Mark as shipped")
        .assert_see_in("#bulk-error", "required")
        .await;

    assert_eq!(Order::find(1).await.expect("the order should load").expect("the order exists").status, "paid");
}

#[laravel::test]
async fn a_deleted_order_in_the_selection_is_ignored(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders")
        .check("[data-test=row-A-1001] .row-select")
        .check("[data-test=row-A-1002] .row-select")
        .await;
    Order::find(1).await.expect("the order should load").expect("it exists").delete().await.expect("the order should delete");
    page.press("Cancel orders")
        .assert_see_in("#flash", "Marked 0 orders as cancelled. Skipped 1 order already shipped.")
        .assert_not_present("[data-test=row-A-1001]")
        .await;
}
