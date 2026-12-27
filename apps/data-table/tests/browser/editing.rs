//! Editing in place: a customer's name in an input that Enter saves and Escape cancels, and a
//! status select that saves as it changes, both through `fetch`.

use crate::support::*;
use app::models::Order;

const CUSTOMER: &str = "[data-test=row-A-1001] .cell-edit";

#[laravel::test]
async fn clicking_a_name_opens_a_focused_input(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .click(CUSTOMER)
        .assert_visible("edit-customer")
        .assert_value("edit-customer", "Donald Knuth")
        .assert_focused("edit-customer")
        .assert_missing(CUSTOMER)
        .await;
}

#[laravel::test]
async fn enter_saves_the_name(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .click(CUSTOMER)
        .fill("edit-customer", "Don Knuth")
        .keys("edit-customer", "Enter")
        .assert_see_in("#toast", "Saved A-1001.")
        .assert_not_present("edit-customer")
        .assert_see_in(CUSTOMER, "Don Knuth")
        .assert_focused(CUSTOMER)
        .await;

    assert_eq!(Order::find(1).await.expect("the order should load").expect("the order exists").customer, "Don Knuth");
}

#[laravel::test]
async fn a_saved_name_survives_a_reload(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .click(CUSTOMER)
        .fill("edit-customer", "Donald E. Knuth")
        .keys("edit-customer", "Enter")
        .assert_see_in("#toast", "Saved")
        .refresh()
        .assert_see_in(CUSTOMER, "Donald E. Knuth")
        .await;
}

#[laravel::test]
async fn the_server_trims_the_name(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .click(CUSTOMER)
        .fill("edit-customer", "   Knuth   ")
        .keys("edit-customer", "Enter")
        .assert_see_in("#toast", "Saved")
        .assert_script(&format!("document.querySelector({CUSTOMER:?}).textContent"), "Knuth")
        .await;
}

#[laravel::test]
async fn typing_slowly_then_enter_saves(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .click(CUSTOMER)
        .clear("edit-customer")
        .type_in_slowly("edit-customer", "DEK\n")
        .assert_see_in("#toast", "Saved A-1001.")
        .assert_see_in(CUSTOMER, "DEK")
        .await;
}

#[laravel::test]
async fn escape_cancels_the_edit(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .click(CUSTOMER)
        .fill("edit-customer", "Nobody")
        .keys("edit-customer", "Escape")
        .assert_not_present("edit-customer")
        .assert_see_in(CUSTOMER, "Donald Knuth")
        .assert_see_nothing_in("#toast")
        .await;

    assert_eq!(Order::find(1).await.expect("the order should load").expect("the order exists").customer, "Donald Knuth");
}

async fn rejects(app: Application, name: &str, error: &str) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .click(CUSTOMER)
        .fill("edit-customer", name)
        .keys("edit-customer", "Enter")
        .assert_see_in(".cell-error", error)
        .assert_attribute("edit-customer", "aria-invalid", "true")
        .assert_value("edit-customer", name)
        .assert_see_nothing_in("#toast")
        .await;

    assert_eq!(Order::find(1).await.expect("the order should load").expect("the order exists").customer, "Donald Knuth");
}

cases!(rejects {
    a_one_letter_name_is_rejected: ("D", "at least 2 characters"),
    a_long_name_is_rejected: (&"x".repeat(41), "greater than 40 characters"),
});

#[laravel::test]
async fn a_rejected_name_can_be_fixed(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .click(CUSTOMER)
        .fill("edit-customer", "D")
        .keys("edit-customer", "Enter")
        .assert_visible(".cell-error")
        .fill("edit-customer", "DK")
        .keys("edit-customer", "Enter")
        .assert_see_in("#toast", "Saved A-1001.")
        .assert_not_present(".cell-error")
        .await;
}

#[laravel::test]
async fn two_rows_edit_one_after_another(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .click(CUSTOMER)
        .fill("edit-customer", "First")
        .keys("edit-customer", "Enter")
        .assert_see_in("#toast", "Saved A-1001.")
        .click("[data-test=row-A-1002] .cell-edit")
        .fill("edit-customer", "Second")
        .keys("edit-customer", "Enter")
        .assert_see_in("#toast", "Saved A-1002.")
        .assert_see_in("[data-test=row-A-1001]", "First")
        .assert_see_in("[data-test=row-A-1002]", "Second")
        .await;
}

#[laravel::test]
async fn markup_in_a_name_shows_as_text(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .click(CUSTOMER)
        .fill("edit-customer", "<b>Bold</b>")
        .keys("edit-customer", "Enter")
        .assert_see_in(CUSTOMER, "<b>Bold</b>")
        .refresh()
        .assert_see_in(CUSTOMER, "<b>Bold</b>")
        .assert_not_present("[data-test=row-A-1001] b")
        .await;
}

async fn status_change(app: Application, number: &str, from: &str, to: &str) {
    let id: i64 = number.trim_start_matches("A-").parse::<i64>().expect("a number") - 1000;
    let select = format!("[data-test=row-{number}] .status-select");

    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .assert_selected(&select, from)
        .select(&select, to)
        .assert_see_in("#toast", &format!("Saved {number}."))
        .refresh()
        .assert_selected(&select, to)
        .await;

    assert_eq!(Order::find(id).await.expect("the order should load").expect("the order exists").status, to);
}

cases!(status_change {
    a_paid_order_ships: ("A-1001", "paid", "shipped"),
    a_pending_order_is_paid: ("A-1004", "pending", "paid"),
    a_shipped_order_goes_back_to_paid: ("A-1002", "shipped", "paid"),
    a_pending_order_is_cancelled: ("A-1004", "pending", "cancelled"),
});

#[laravel::test]
async fn a_cancelled_order_cant_reopen(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .select("[data-test=row-A-1003] .status-select", "paid")
        .assert_see_in("#toast", "A cancelled order can't be reopened.")
        .assert_selected("[data-test=row-A-1003] .status-select", "cancelled")
        .refresh()
        .assert_selected("[data-test=row-A-1003] .status-select", "cancelled")
        .await;
}

#[laravel::test]
async fn the_status_select_is_labelled_per_order(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .assert_aria_attribute("[data-test=row-A-1007] .status-select", "label", "Status of A-1007")
        .assert_aria_attribute("[data-test=row-A-1007] .cell-edit", "label", "Edit customer of A-1007")
        .await;
}
