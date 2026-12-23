//! Sorting by a column's heading: the first click sorts ascending, the next descending, and
//! `aria-sort` follows.

use crate::support::*;

async fn sorted_by(app: Application, path: &str, first: [&str; 3], column: &str, sorted: &str) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit(path)
        .assert_attribute(&format!("#orders th[data-col={column}]"), "aria-sort", sorted)
        .await;

    assert_eq!(&page.script::<Vec<String>>(NUMBERS).await[..3], &first);
}

cases!(sorted_by {
    the_default_is_by_number: ("/orders", ["A-1001", "A-1002", "A-1003"], "number", "ascending"),
    by_number_descending: ("/orders?sort=number&dir=desc", ["A-1037", "A-1036", "A-1035"], "number", "descending"),
    by_total_ascending: ("/orders?sort=total&dir=asc", ["A-1019", "A-1013", "A-1032"], "total", "ascending"),
    by_total_descending: ("/orders?sort=total&dir=desc", ["A-1025", "A-1006", "A-1031"], "total", "descending"),
    by_customer_ascending: ("/orders?sort=customer&dir=asc", ["A-1012", "A-1024", "A-1036"], "customer", "ascending"),
    by_customer_descending_keeps_ties_in_order: ("/orders?sort=customer&dir=desc", ["A-1007", "A-1019", "A-1031"], "customer", "descending"),
    by_date_ascending: ("/orders?sort=placed_on&dir=asc", ["A-1028", "A-1018", "A-1008"], "placed_on", "ascending"),
    by_date_descending_keeps_ties_in_order: ("/orders?sort=placed_on&dir=desc", ["A-1005", "A-1033", "A-1015"], "placed_on", "descending"),
    by_status_ascending: ("/orders?sort=status&dir=asc", ["A-1003", "A-1007", "A-1011"], "status", "ascending"),
});

async fn clicking(app: Application, heading: &str, column: &str, times: usize, first: &str, sorted: &str) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders").await;
    for _ in 0..times {
        page.click(&format!("#orders th[data-col={column}] a")).assert_see_in(&format!("#orders th[data-col={column}]"), heading).await;
    }
    page.assert_aria_attribute(&format!("#orders th[data-col={column}]"), "sort", sorted).await;

    assert_eq!(page.script::<Vec<String>>(NUMBERS).await[0], first);
}

cases!(clicking {
    one_click_on_total_sorts_ascending: ("Total", "total", 1, "A-1019", "ascending"),
    two_clicks_on_total_sort_descending: ("Total", "total", 2, "A-1025", "descending"),
    three_clicks_on_total_sort_ascending_again: ("Total", "total", 3, "A-1019", "ascending"),
    one_click_on_order_sorts_descending: ("Order", "number", 1, "A-1037", "descending"),
    one_click_on_placed_sorts_by_date: ("Placed", "placed_on", 1, "A-1028", "ascending"),
});

#[laravel::test]
async fn only_the_sorted_column_has_a_direction(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders?sort=total&dir=desc")
        .assert_count("#orders th[aria-sort=descending]", 1)
        .assert_count("#orders th[aria-sort=none]", 5)
        .assert_count("#orders th[aria-sort=ascending]", 0)
        .await;
}

#[laravel::test]
async fn sorting_returns_to_the_first_page(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    app.visit("/orders?page=3")
        .assert_see_in("#page-info", "Page 3 of 4")
        .click("#orders th[data-col=total] a")
        .assert_see_in("#page-info", "Page 1 of 4")
        .assert_query_string_missing("page")
        .await;
}

#[laravel::test]
async fn sorting_keeps_the_filters(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders?status=pending")
        .click("#orders th[data-col=total] a")
        .assert_query_string_has("status", "pending")
        .assert_query_string_has("sort", "total")
        .assert_count("#orders tbody tr", 9)
        .await;

    assert_eq!(page.script::<Vec<String>>(NUMBERS).await[0], "A-1032");
}

#[laravel::test]
async fn the_next_page_keeps_the_sort(app: Application) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit("/orders?sort=total&dir=desc")
        .click("#pager a[rel=next]")
        .assert_query_string_has("sort", "total")
        .assert_query_string_has("dir", "desc")
        .assert_query_string_has("page", "2")
        .await;

    assert_eq!(page.script::<Vec<String>>(NUMBERS).await.len(), 10);
}

/// `#[laravel::query]` drops a value its rules refuse, so a stale or forged link still shows a table.
async fn falls_back(app: Application, path: &str, column: &str, sorted: &str, first: &str) {
    app::seed(37).await.expect("the orders should be seeded");
    let page = app.visit(path)
        .assert_attribute(&format!("#orders th[data-col={column}]"), "aria-sort", sorted)
        .await;

    assert_eq!(page.script::<Vec<String>>(NUMBERS).await[0], first);
}

cases!(falls_back {
    an_unknown_sort_column_sorts_by_number: ("/orders?sort=password", "number", "ascending", "A-1001"),
    an_unknown_direction_sorts_ascending: ("/orders?sort=total&dir=sideways", "total", "ascending", "A-1019"),
    an_unknown_page_size_shows_ten: ("/orders?per=7", "number", "ascending", "A-1001"),
    a_page_that_isnt_a_number_shows_the_first: ("/orders?page=two", "number", "ascending", "A-1001"),
});
