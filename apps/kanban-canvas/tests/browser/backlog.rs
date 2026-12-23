//! A list that has a thousand rows and renders about fourteen.

use crate::support::*;

#[laravel::test]
async fn a_row_out_of_view_isnt_on_the_page_until_the_list_scrolls(app: Application) {
    app.visit("/backlog")
        .assert_see("Card 1")
        .assert_dont_see("Card 500")
        .assert_not_present(".row:nth-child(20)")
        .fill("find", "Card 500")
        .keys("find", "Enter")
        .press("Card 500")
        .assert_see_in("#picked", "1 picked")
        .assert_see_in(".row[aria-pressed=true]", "Card 500")
        .assert_dont_see("Card 1")
        .await;
}

/// Each click renders every row again, and the rows just outside the view are on the page.
#[laravel::test]
async fn rows_at_the_edge_scroll_into_view_as_they_are_clicked(app: Application) {
    let page = app.visit("/backlog").await;
    for number in [1, 10, 12, 14, 16, 18, 20, 22] {
        page.press(&format!("Card {number}")).await;
    }

    page.assert_see_in("#picked", "8 picked")
        .press("Card 22")
        .assert_see_in("#picked", "7 picked")
        .await;
}
