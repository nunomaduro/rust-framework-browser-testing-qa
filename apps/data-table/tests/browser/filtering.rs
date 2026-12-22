//! Searching, filtering by status, page sizes, and pages.

use crate::support::*;

async fn searching(app: Application, q: &str, expected: &[&str]) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders");
    page.fill("q", q)
        .press("Search")
        .assert_query_string_has("q", q)
        .assert_value("q", q)
        .await;

    assert_eq!(page.script::<Vec<String>>(NUMBERS).await, expected);
}

cases!(searching {
    a_first_name_finds_its_orders: ("Ada", &["A-1012", "A-1024", "A-1036"]),
    a_last_name_finds_its_orders: ("Turing", &["A-1010", "A-1022", "A-1034"]),
    a_search_ignores_case: ("knuth", &["A-1001", "A-1013", "A-1025", "A-1037"]),
    an_order_number_finds_the_order: ("A-1037", &["A-1037"]),
    part_of_a_number_finds_several: ("A-103", &["A-1030", "A-1031", "A-1032", "A-1033", "A-1034", "A-1035", "A-1036", "A-1037"]),
    a_hyphenated_name_is_found: ("Berners-Lee", &["A-1007", "A-1019", "A-1031"]),
});

#[laravel::test]
async fn a_search_without_matches_shows_the_empty_state(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .fill("q", "Hopperstein")
        .press("Search")
        .assert_see_in("#empty", "No orders match.")
        .assert_not_present("#orders")
        .assert_see_in("#count", "0 orders")
        .assert_see_in("#page-info", "Page 1 of 1")
        .await;
}

#[laravel::test]
async fn a_search_with_punctuation_round_trips(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .fill("q", "50% & \"more\"")
        .press("Search")
        .assert_value("q", "50% & \"more\"")
        .assert_query_string_has("q", "50% & \"more\"")
        .assert_see("No orders match.")
        .await;
}

async fn by_status(app: Application, status: &str, count: usize, first: &str) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders");
    page.select("status", status)
        .assert_query_string_has("status", status)
        .assert_selected("status", status)
        .assert_see_in("#count", &format!("{count} orders"))
        .await;

    assert_eq!(page.script::<Vec<String>>(NUMBERS).await[0], first);
}

cases!(by_status {
    choosing_pending_submits_at_once: ("pending", 9, "A-1004"),
    choosing_paid_submits_at_once: ("paid", 10, "A-1001"),
    choosing_shipped_submits_at_once: ("shipped", 9, "A-1002"),
    choosing_cancelled_submits_at_once: ("cancelled", 9, "A-1003"),
});

#[laravel::test]
async fn any_status_clears_the_filter(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders?status=paid")
        .assert_see_in("#count", "10 orders")
        .select("status", "")
        .assert_see_in("#count", "37 orders")
        .assert_selected("status", "")
        .await;
}

#[laravel::test]
async fn search_and_status_combine(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders?status=paid");
    page.fill("q", "Knuth")
        .press("Search")
        .await;

    assert_eq!(page.script::<Vec<String>>(NUMBERS).await, ["A-1001", "A-1013", "A-1025", "A-1037"]);
}

async fn pages(app: Application, per: &str, rows: usize, info: &str) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .select("per", per)
        .assert_count("#orders tbody tr", rows)
        .assert_see_in("#page-info", info)
        .assert_selected("per", per)
        .await;
}

cases!(pages {
    ten_a_page_makes_four_pages: ("10", 10, "Page 1 of 4"),
    twenty_five_a_page_makes_two_pages: ("25", 25, "Page 1 of 2"),
    fifty_a_page_makes_one_page: ("50", 37, "Page 1 of 1"),
});

#[laravel::test]
async fn the_last_page_holds_the_rest(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders");
    page.click("Next")
        .click("Next")
        .click("Next")
        .assert_see_in("#page-info", "Page 4 of 4")
        .assert_dont_see_link("Next")
        .assert_see_link("Previous")
        .assert_see_in("#page-total", "$1,882.22")
        .await;

    assert_eq!(page.script::<Vec<String>>(NUMBERS).await, ["A-1031", "A-1032", "A-1033", "A-1034", "A-1035", "A-1036", "A-1037"]);
}

#[laravel::test]
async fn the_first_page_has_no_previous_link(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .assert_dont_see_link("Previous")
        .assert_see_in("#page-total", "Page total: $2,405.45")
        .click("Next")
        .click("Previous")
        .assert_see_in("#page-info", "Page 1 of 4")
        .await;
}

#[laravel::test]
async fn a_page_past_the_end_shows_the_last(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders?page=99").assert_see_in("#page-info", "Page 4 of 4").await;
}

#[laravel::test]
async fn back_returns_to_the_previous_filter(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders")
        .select("status", "shipped")
        .assert_see_in("#count", "9 orders")
        .back()
        .assert_query_string_missing("status")
        .assert_see_in("#count", "37 orders")
        .await;
}
