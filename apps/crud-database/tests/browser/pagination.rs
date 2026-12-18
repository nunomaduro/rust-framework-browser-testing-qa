use crate::support::*;

#[laravel::test]
async fn ten_books_fit_on_one_page(app: Application) {
    numbered(10).await;

    app.visit("/books")
        .await
        .assert_count("#books tbody tr", 10)
        .assert_see_in("#page", "Page 1 of 1")
        .assert_dont_see_link("2")
        .await;
}

/// `count` books make `pages` pages, and the last page holds the rest.
async fn paginates(app: Application, count: usize, pages: usize, on_last: usize) {
    numbered(count).await;

    app.visit("/books")
        .await
        .assert_count("#books tbody tr", count.min(10))
        .assert_see_in("#page", &format!("Page 1 of {pages}"))
        .navigate(&format!("/books?page={pages}"))
        .assert_see_in("#page", &format!("Page {pages} of {pages}"))
        .assert_count("#books tbody tr", on_last)
        .await;
}

cases!(paginates {
    eleven_books_make_two_pages: (11, 2, 1),
    twenty_books_make_two_full_pages: (20, 2, 10),
    twenty_one_books_make_three_pages: (21, 3, 1),
    thirty_five_books_make_four_pages: (35, 4, 5),
});

#[laravel::test]
async fn the_next_link_goes_to_page_two(app: Application) {
    numbered(25).await;

    app.visit("/books")
        .await
        .assert_see_in("#books", "Book 01")
        .assert_dont_see_in("#books", "Book 11")
        .click("Next »")
        .assert_query_string_has("page", "2")
        .assert_see_in("#page", "Page 2 of 3")
        .assert_see_in("#books", "Book 11")
        .assert_dont_see_in("#books", "Book 01")
        .assert_attribute("#pagination [aria-current=page]", "aria-current", "page")
        .await;
}

#[laravel::test]
async fn the_previous_link_goes_back_a_page(app: Application) {
    numbered(25).await;

    app.visit("/books?page=3")
        .await
        .assert_see_in("#books", "Book 21")
        .click("« Previous")
        .assert_query_string_has("page", "2")
        .assert_see_in("#books", "Book 11")
        .await;
}

#[laravel::test]
async fn a_page_number_link_opens_that_page(app: Application) {
    numbered(25).await;

    app.visit("/books")
        .await
        .click("#pagination a[href$='page=3']")
        .assert_see_in("#page", "Page 3 of 3")
        .assert_count("#books tbody tr", 5)
        .await;
}

#[laravel::test]
async fn the_first_page_has_no_previous_link(app: Application) {
    numbered(25).await;

    app.visit("/books")
        .await
        .assert_not_present("#pagination a[href$='page=0']")
        .assert_source_in_has("#pagination", "<span>« Previous</span>")
        .await;
}

#[laravel::test]
async fn the_last_page_has_no_next_link(app: Application) {
    numbered(25).await;

    app.visit("/books?page=3")
        .await
        .assert_source_in_has("#pagination", "<span>Next »</span>")
        .await;
}

#[laravel::test]
async fn paging_keeps_the_filters(app: Application) {
    numbered(25).await;

    app.visit("/books")
        .await
        .select("sort", "newest")
        .select("genre", "fiction")
        .press("Filter")
        .assert_see_in("#books", "Book 25")
        .click("Next »")
        .assert_query_string_has("page", "2")
        .assert_query_string_has("sort", "newest")
        .assert_query_string_has("genre", "fiction")
        .assert_selected("sort", "newest")
        .assert_see_in("#books", "Book 15")
        .await;
}

#[laravel::test]
async fn paging_a_search_keeps_the_search(app: Application) {
    numbered(25).await;

    app.visit("/books?q=Book+1")
        .await
        .assert_count("#books tbody tr", 10)
        .assert_see_in("#page", "Page 1 of 1")
        .assert_value("q", "Book 1")
        .await;
}

#[laravel::test]
async fn a_page_past_the_end_is_empty(app: Application) {
    numbered(15).await;

    app.visit("/books?page=9").await.assert_see("No books match.").await;
}

#[laravel::test]
async fn back_and_forward_move_between_pages(app: Application) {
    numbered(25).await;

    app.visit("/books")
        .await
        .click("Next »")
        .click("Next »")
        .assert_see_in("#page", "Page 3 of 3")
        .back()
        .assert_see_in("#page", "Page 2 of 3")
        .back()
        .assert_see_in("#page", "Page 1 of 3")
        .forward()
        .assert_see_in("#page", "Page 2 of 3")
        .await;
}
