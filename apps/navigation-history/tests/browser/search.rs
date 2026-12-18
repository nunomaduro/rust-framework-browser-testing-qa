use crate::support::*;

/// The query string decides what the search shows: the summary, how many rows, and the first.
async fn shows(app: Application, url: &str, summary: &str, count: usize, first: &str) {
    app.visit(url)
        .await
        .assert_see_in("#summary", summary)
        .assert_count("#results li:not(.empty)", count)
        .assert_see_in("#results li:first-child", first)
        .await;
}

cases!(shows {
    everything: ("/search", "23 found, page 1 of 5", 5, "Apple"),
    the_second_page: ("/search?page=2", "23 found, page 2 of 5", 5, "Blueberry"),
    the_last_page: ("/search?page=5", "23 found, page 5 of 5", 3, "Orange"),
    everything_reversed: ("/search?sort=reverse", "23 found, page 1 of 5", 5, "Peach"),
    the_last_page_reversed: ("/search?sort=reverse&page=5", "page 5 of 5", 3, "Avocado"),
    berries: ("/search?q=berry", "3 found, page 1 of 1", 3, "Blackberry"),
    berries_in_capitals: ("/search?q=BERRY", "3 found", 3, "Blackberry"),
    berries_in_stock: ("/search?q=berry&stock=1", "1 found", 1, "Blueberry"),
    everything_in_stock: ("/search?stock=1", "16 found, page 1 of 4", 5, "Apple"),
    the_last_page_in_stock: ("/search?stock=1&page=4", "page 4 of 4", 1, "Peach"),
    grapes: ("/search?q=grape", "2 found", 2, "Grape"),
    grapes_reversed: ("/search?q=grape&sort=reverse", "2 found", 2, "Grapefruit"),
    two_letters: ("/search?q=ap", "5 found, page 1 of 1", 5, "Apple"),
    a_match_inside_words: ("/search?q=an", "4 found", 4, "Banana"),
    no_match: ("/search?q=zz", "0 found, page 1 of 1", 0, "Nothing here."),
    an_encoded_space: ("/search?q=a%20b", "0 found", 0, "Nothing here."),
    every_filter_at_once: ("/search?q=e&stock=1&sort=reverse&page=2", "9 found, page 2 of 2", 4, "Date"),
    an_unknown_sort_is_ignored: ("/search?sort=bogus", "23 found, page 1 of 5", 5, "Apple"),
    page_zero_is_ignored: ("/search?page=0", "page 1 of 5", 5, "Apple"),
    a_page_that_isnt_a_number_is_ignored: ("/search?page=abc", "page 1 of 5", 5, "Apple"),
    a_search_too_long_is_ignored: (&format!("/search?q={}", "a".repeat(31)), "23 found", 5, "Apple"),
});

#[laravel::test]
async fn searching_puts_the_form_in_the_query_string(app: Application) {
    app.visit("/search")
        .await
        .fill("q", "berry")
        .press("Find")
        .assert_path_is("/search")
        .assert_query_string_has("q", "berry")
        .assert_query_string_has("sort", "name")
        .assert_query_string_missing("stock")
        .assert_query_string_missing("page")
        .assert_see_in("#summary", "3 found")
        .await;
}

#[laravel::test]
async fn every_filter_goes_in_the_query_string_and_stays_in_the_form(app: Application) {
    app.visit("/search")
        .await
        .fill("q", "berry")
        .select("sort", "reverse")
        .check("stock")
        .press("Find")
        .assert_query_string_has("sort", "reverse")
        .assert_query_string_has("stock", "1")
        .assert_value("q", "berry")
        .assert_selected("sort", "reverse")
        .assert_checked("stock")
        .assert_see_in("#summary", "1 found")
        .await;
}

#[laravel::test]
async fn a_search_with_a_space_is_encoded(app: Application) {
    app.visit("/search")
        .await
        .fill("q", "a b")
        .press("Find")
        .assert_query_string_has("q", "a b")
        .assert_value("q", "a b")
        .await;
}

#[laravel::test]
async fn paging_keeps_the_search_and_order(app: Application) {
    app.visit("/search?q=e&sort=reverse")
        .await
        .assert_see_in("#summary", "14 found, page 1 of 3")
        .click("Older")
        .assert_query_string_has("q", "e")
        .assert_query_string_has("sort", "reverse")
        .assert_query_string_has("page", "2")
        .click("Older")
        .assert_query_string_has("page", "3")
        .assert_not_present("#pages a[rel=next]")
        .click("Newer")
        .assert_query_string_has("page", "2")
        .await;
}

#[laravel::test]
async fn paging_keeps_the_stock_filter(app: Application) {
    app.visit("/search?stock=1")
        .await
        .click("Older")
        .assert_query_string_has("stock", "1")
        .assert_query_string_has("page", "2")
        .assert_see_in("#summary", "16 found, page 2 of 4")
        .await;
}

#[laravel::test]
async fn the_first_page_has_no_newer_link(app: Application) {
    app.visit("/search").await.assert_not_present("#pages a[rel=prev]").assert_see_link("Older").await;
}

#[laravel::test]
async fn back_returns_to_the_previous_search(app: Application) {
    app.visit("/search")
        .await
        .fill("q", "berry")
        .press("Find")
        .assert_see_in("#summary", "3 found")
        .back()
        .assert_path_is("/search")
        .assert_query_string_missing("q")
        .assert_see_in("#summary", "23 found")
        .forward()
        .assert_query_string_has("q", "berry")
        .await;
}

#[laravel::test]
async fn a_shortcut_opens_a_search(app: Application) {
    app.visit("/")
        .await
        .assert_see_in("#shortcuts a[href^='/search']", "Berries, last first")
        .click("#shortcuts a[href^='/search']")
        .assert_query_string_has("sort", "reverse")
        .assert_see_in("#results li:first-child", "Cranberry")
        .assert_selected("sort", "reverse")
        .await;
}
