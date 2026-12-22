//! Hiding columns from a menu. The choice stays in this browser for later visits, and the export
//! follows it.

use crate::support::*;

#[laravel::test]
async fn the_menu_opens_and_closes(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .assert_missing("#column-menu")
        .assert_aria_attribute("#columns-button", "expanded", "false")
        .press("Columns")
        .assert_visible("#column-menu")
        .assert_aria_attribute("#columns-button", "expanded", "true")
        .press("Columns")
        .assert_missing("#column-menu")
        .await;
}

#[laravel::test]
async fn every_column_starts_shown(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .press("Columns")
        .assert_checked("col-customer")
        .assert_checked("col-email")
        .assert_checked("col-status")
        .assert_checked("col-total")
        .assert_checked("col-placed_on")
        .assert_not_present("col-number")
        .await;
}

async fn hides(app: Application, key: &str, sample: &str) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .assert_see(sample)
        .press("Columns")
        .uncheck(&format!("col-{key}"))
        .assert_missing(&format!("#orders th[data-col={key}]"))
        .assert_missing(&format!("[data-test=row-A-1001] td[data-col={key}]"))
        .assert_dont_see(sample)
        .assert_visible("#orders th[data-col=number]")
        .await;
}

cases!(hides {
    hiding_email: ("email", "donald@example.com"),
    hiding_total: ("total", "$84.19"),
    hiding_placed: ("placed_on", "2026-11-12"),
    hiding_customer: ("customer", "Donald Knuth"),
});

#[laravel::test]
async fn a_hidden_column_stays_hidden_on_the_next_page(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .press("Columns")
        .uncheck("col-email")
        .click("Next")
        .assert_see_in("#page-info", "Page 2")
        .assert_missing("#orders th[data-col=email]")
        .assert_dont_see("@example.com")
        .await;
}

#[laravel::test]
async fn a_hidden_column_stays_hidden_after_a_reload(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .press("Columns")
        .uncheck("col-status")
        .refresh()
        .assert_missing("#orders th[data-col=status]")
        .press("Columns")
        .assert_not_checked("col-status")
        .await;
}

#[laravel::test]
async fn showing_every_column_again(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .press("Columns")
        .uncheck("col-email")
        .uncheck("col-total")
        .press("Show every column")
        .assert_visible("#orders th[data-col=email]")
        .assert_visible("#orders th[data-col=total]")
        .assert_checked("col-email")
        .assert_script("localStorage.getItem('orders.hidden')", serde_json::Value::Null)
        .await;
}

#[laravel::test]
async fn hiding_every_optional_column_leaves_the_number(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders");
    page.press("Columns").await;
    for key in ["customer", "email", "status", "total", "placed_on"] {
        page.uncheck(&format!("col-{key}")).await;
    }
    page.assert_count("#orders th:not(.col-hidden)", 2)
        .assert_see("A-1001")
        .await;
}

#[laravel::test]
async fn a_new_test_starts_with_every_column(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .assert_script("localStorage.getItem('orders.hidden')", serde_json::Value::Null)
        .assert_visible("#orders th[data-col=email]")
        .await;
}
