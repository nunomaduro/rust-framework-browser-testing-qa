//! Steps that change a page of 20,000 rows.

use crate::support::*;

#[laravel::test]
async fn fill_and_slow_typing_filter_20_000_rows(app: Application) {
    let page = app.visit(BIG).await;

    within(9000, "fill the search", page.fill("Search", "user:1999").assert_see_in("#shown", "3 of 20,000 entries")).await;
    page.assert_visible("[data-row='1999']").assert_visible("[data-row='19998']").assert_missing("[data-row='2000']").await;

    within(3000, "type one key slowly", page.type_in_slowly("#q", "8").assert_see_in("#shown", "1 of 20,000 entries")).await;
    page.assert_value("q", "user:19998").assert_visible("[data-row='19998']").assert_missing("[data-row='1999']").await;

    within(16000, "clear the search", page.clear("q").assert_see_in("#shown", "20,000 of 20,000 entries")).await;
    within(10000, "type ten keys slowly", page.type_in_slowly("q", "job 19992").assert_see_in("#shown", "1 of 20,000 entries")).await;
    page.assert_visible("[data-row='19992']").await;
}

#[laravel::test]
async fn select_finds_an_option_among_10_000_by_value_and_by_label(app: Application) {
    let page = app.visit("/incidents").await;
    within(4000, "open 10,000 options twice", page.navigate("/fleet?hosts=10000")).await;

    within(1000, "select by value", page.select("host", "h-10000").assert_selected("host", "h-10000")).await;
    within(1000, "select by label", page.select("Host", "web-09999.eu-west-1").assert_selected("host", "h-09999")).await;
    page.assert_not_selected("host", "h-10000").press("Open host").assert_path_is("/fleet/host").assert_see_in(":is(h1)", "web-09999.eu-west-1").await;
}

#[laravel::test]
async fn select_chooses_several_of_10_000_options(app: Application) {
    let page = app.visit("/fleet?hosts=10000").await;

    within(1000, "select three of 10,000", page.select("maintenance", ["h-00002", "web-10000.eu-west-1", "h-05000"])).await;
    page.assert_see_in("#maintenance-count", "3 hosts in maintenance").await;
    let chosen: Vec<String> = page.script("[...document.getElementById('maintenance').selectedOptions].map((option) => option.value)").await;
    assert_eq!(chosen, ["h-00002", "h-05000", "h-10000"]);

    let labels: Vec<String> = (9801..=10000).map(|host| format!("web-{host:05}.eu-west-1")).collect();
    within(5000, "select 200 labels of 10,000", page.select("maintenance", &labels)).await;
    page.assert_see_in("#maintenance-count", "200 hosts in maintenance").assert_selected("maintenance", "h-09801").assert_not_selected("maintenance", "h-09800").await;
}

#[laravel::test]
async fn a_checkbox_among_20_000_is_checked_by_its_value(app: Application) {
    let page = app.visit(BIG).await;

    within(4500, "check by value", page.check(("ids[]", "19999"))).await;
    within(4000, "assert_checked by value", page.assert_checked(("ids[]", "19999")).assert_not_checked(("ids[]", "19998"))).await;
    within(1000, "assert_indeterminate", page.assert_indeterminate("select-all")).await;
    page.assert_see_in("#selected", "1 selected").await;

    within(13000, "check all 20,000", page.check("Select all").assert_see_in("#selected", "20,000 selected")).await;
    page.assert_checked("select-all").assert_checked(("ids[]", "1")).assert_script("document.querySelectorAll('[name=\"ids[]\"]:checked').length", 20000).await;

    within(4000, "uncheck by value", page.uncheck(("ids[]", "20000"))).await;
    page.assert_indeterminate("Select all").assert_not_checked("select-all").assert_see_in("#selected", "19,999 selected").await;
}

#[laravel::test]
async fn a_click_scrolls_400_000_pixels_to_its_row_and_back(app: Application) {
    let page = app.visit(BIG).await;

    within(5000, "click 400,000 pixels down", page.click("[data-row='19990'] .ack")).await;
    page.assert_data_attribute("[data-row='19990']", "acked", "true").assert_attribute_missing("[data-row='19980']", "data-acked").await;
    let scrolled: f64 = page.script("scrollY").await;
    assert!(scrolled > 400_000.0, "the page scrolled to {scrolled}");

    within(5500, "click back at the top", page.click("[data-row='2'] .inspect").assert_see_in("#drawer", "Entry 2")).await;
    let scrolled: f64 = page.script("scrollY").await;
    assert!(scrolled < 1000.0, "the page scrolled to {scrolled}");
}

#[laravel::test]
async fn hover_reaches_a_row_far_down(app: Application) {
    let page = app.visit(BIG).await;

    within(4000, "hover far down", page.hover("[data-row='15000'] .message").assert_see_in("#hovered", "Hovering entry 15000")).await;
}

#[laravel::test]
async fn a_drag_joins_two_rows_far_apart(app: Application) {
    let page = app.visit(BIG).await;

    within(20000, "drag across 19,992 rows", page.drag("[data-row='3'] .grip", "[data-row='19995'] .message")).await;

    page.assert_see_in("#compare", "Comparing entry 3 with entry 19995").await;
}

#[laravel::test]
async fn keys_move_the_cursor_through_20_000_rows(app: Application) {
    let page = app.visit(BIG).await;

    within(9500, "three keys", page.keys("#log", ["j", "j", "ArrowDown"]).assert_see_in("#cursor", "Entry 3 focused")).await;
    within(5500, "End", page.keys("#log", "End").assert_see_in("#cursor", "Entry 20000 focused")).await;
    within(8500, "keys on the focused table", page.keys(":focus", ["k", "x", "Enter"]).assert_see_in("#drawer", "Entry 19999")).await;

    page.assert_aria_attribute("[data-row='19999']", "selected", "true").assert_checked(("ids[]", "19999")).assert_see_in("#selected", "1 selected").await;
}
