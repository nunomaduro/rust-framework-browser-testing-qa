//! Selecting rows: the "select all" box turns indeterminate, the bulk bar counts the selection
//! and its total, and Shift with an arrow key extends it.

use crate::support::*;

#[laravel::test]
async fn nothing_is_selected_at_first(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .assert_not_checked("#select-all")
        .assert_script("document.getElementById('select-all').indeterminate", false)
        .assert_missing("#bulk")
        .await;
}

#[laravel::test]
async fn one_row_makes_select_all_indeterminate(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("[data-test=row-A-1001] .row-select")
        .assert_indeterminate("#select-all")
        .assert_visible("#bulk")
        .assert_see_in("#selected-count", "1 selected")
        .assert_see_in("#selected-total", "($84.19)")
        .assert_attribute_contains("[data-test=row-A-1001]", "class", "selected")
        .await;
}

async fn some_rows(app: Application, numbers: &[&str], count: &str, total: &str) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders").await;
    for number in numbers {
        page.check(&format!("[data-test=row-{number}] .row-select")).await;
    }
    page.assert_see_in("#selected-count", count)
        .assert_see_in("#selected-total", total)
        .assert_indeterminate("#select-all")
        .await;
}

cases!(some_rows {
    two_rows_add_up: (&["A-1001", "A-1002"], "2 selected", "($247.57)"),
    three_rows_add_up: (&["A-1001", "A-1002", "A-1003"], "3 selected", "($490.14)"),
    nine_rows_stay_indeterminate: (&["A-1001", "A-1002", "A-1003", "A-1004", "A-1005", "A-1006", "A-1007", "A-1008", "A-1009"], "9 selected", "$"),
});

#[laravel::test]
async fn every_row_checks_select_all(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders").await;
    for number in 1001..=1010 {
        page.check(&format!("[data-test=row-{}] .row-select", format!("A-{number}"))).await;
    }
    page.assert_checked("#select-all")
        .assert_script("document.getElementById('select-all').indeterminate", false)
        .assert_see_in("#selected-count", "10 selected")
        .assert_see_in("#selected-total", "($2,405.45)")
        .await;
}

#[laravel::test]
async fn select_all_selects_the_page(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("#select-all")
        .assert_count(".row-select:checked", 10)
        .assert_count("tr.selected", 10)
        .assert_see_in("#selected-count", "10 selected")
        .await;
}

#[laravel::test]
async fn select_all_from_indeterminate_selects_everything(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("[data-test=row-A-1003] .row-select")
        .assert_indeterminate("#select-all")
        .click("#select-all")
        .assert_checked("#select-all")
        .assert_count(".row-select:checked", 10)
        .await;
}

#[laravel::test]
async fn unchecking_select_all_clears_the_page(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("#select-all")
        .uncheck("#select-all")
        .assert_count(".row-select:checked", 0)
        .assert_missing("#bulk")
        .await;
}

#[laravel::test]
async fn unchecking_the_last_row_hides_the_bar(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("[data-test=row-A-1004] .row-select")
        .uncheck("[data-test=row-A-1004] .row-select")
        .assert_missing("#bulk")
        .assert_not_checked("#select-all")
        .assert_script("document.getElementById('select-all').indeterminate", false)
        .await;
}

#[laravel::test]
async fn unchecking_one_of_all_makes_it_indeterminate(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("#select-all")
        .uncheck("[data-test=row-A-1005] .row-select")
        .assert_indeterminate("#select-all")
        .assert_see_in("#selected-count", "9 selected")
        .await;
}

#[laravel::test]
async fn clear_selection_empties_it(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("[data-test=row-A-1001] .row-select")
        .check("[data-test=row-A-1002] .row-select")
        .press("Clear selection")
        .assert_count(".row-select:checked", 0)
        .assert_missing("#bulk")
        .await;
}

#[laravel::test]
async fn space_toggles_a_focused_row(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .keys("[data-test=row-A-1002] .row-select", " ")
        .assert_checked("[data-test=row-A-1002] .row-select")
        .assert_see_in("#selected-count", "1 selected")
        .keys("[data-test=row-A-1002] .row-select", " ")
        .assert_not_checked("[data-test=row-A-1002] .row-select")
        .await;
}

#[laravel::test]
async fn shift_down_extends_the_selection(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .keys("[data-test=row-A-1003] .row-select", ["Shift+ArrowDown", "Shift+ArrowDown"])
        .assert_checked("[data-test=row-A-1003] .row-select")
        .assert_checked("[data-test=row-A-1004] .row-select")
        .assert_checked("[data-test=row-A-1005] .row-select")
        .assert_not_checked("[data-test=row-A-1006] .row-select")
        .assert_focused("[data-test=row-A-1005] .row-select")
        .assert_see_in("#selected-count", "3 selected")
        .await;
}

#[laravel::test]
async fn shift_up_extends_the_selection_upward(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .keys("[data-test=row-A-1003] .row-select", "Shift+ArrowUp")
        .assert_checked("[data-test=row-A-1002] .row-select")
        .assert_checked("[data-test=row-A-1003] .row-select")
        .assert_not_checked("[data-test=row-A-1001] .row-select")
        .await;
}

#[laravel::test]
async fn shift_down_stops_at_the_last_row(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .keys("[data-test=row-A-1010] .row-select", "Shift+ArrowDown")
        .assert_not_checked("[data-test=row-A-1010] .row-select")
        .assert_focused("[data-test=row-A-1010] .row-select")
        .await;
}

#[laravel::test]
async fn the_selection_ends_with_the_page(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .check("[data-test=row-A-1001] .row-select")
        .click("Next")
        .click("Previous")
        .assert_not_checked("[data-test=row-A-1001] .row-select")
        .assert_missing("#bulk")
        .await;
}
