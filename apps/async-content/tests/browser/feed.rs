use crate::support::*;

/// The first page of items arrives after the server's delay.
async fn first_page(app: Application, ms: u64) {
    app.visit(&format!("/feed?ms={ms}"))
        .await
        .assert_count("#items li", 5)
        .assert_see_in("#items li:first-child", "Item 1")
        .assert_see_in("#items li:last-child", "Item 5")
        .assert_missing("#loading")
        .assert_title("Feed (5)")
        .await;
}

cases!(first_page {
    items_at_once: (0),
    items_after_200_ms: (200),
    items_after_800_ms: (800),
    items_after_1500_ms: (1500),
    items_after_2_seconds: (2000),
    items_after_3_seconds: (3000),
});

#[laravel::test]
async fn the_feed_says_it_is_loading(app: Application) {
    app.visit("/feed?ms=2500").await.assert_see_in("#loading", "Loading...").assert_button_disabled("Load more").await;
}

#[laravel::test]
async fn load_more_appends_the_next_page(app: Application) {
    app.visit("/feed")
        .await
        .press("Load more")
        .assert_count("#items li", 10)
        .assert_see_in("#items li:nth-child(6)", "Item 6")
        .assert_see_in("#items li:last-child", "Item 10")
        .assert_title("Feed (10)")
        .await;
}

#[laravel::test]
async fn the_button_is_busy_while_loading_more(app: Application) {
    app.visit("/feed?ms=1500")
        .await
        .assert_count("#items li", 5)
        .press("Load more")
        .assert_attribute("#more", "aria-busy", "true")
        .assert_button_disabled("Load more")
        .assert_count("#items li", 10)
        .assert_attribute_missing("#more", "aria-busy")
        .await;
}

#[laravel::test]
async fn loading_everything_ends_the_feed(app: Application) {
    app.visit("/feed?ms=100")
        .await
        .press("Load more")
        .assert_count("#items li", 10)
        .press("Load more")
        .assert_count("#items li", 15)
        .assert_see_in("#items li:last-child", "Item 15")
        .assert_visible("#end")
        .assert_see("That's everything.")
        .assert_missing("#more")
        .await;
}

#[laravel::test]
async fn the_end_is_hidden_until_the_last_page(app: Application) {
    app.visit("/feed").await.assert_count("#items li", 5).assert_missing("#end").await;
}

#[laravel::test]
async fn a_refresh_starts_the_feed_over(app: Application) {
    app.visit("/feed")
        .await
        .press("Load more")
        .assert_count("#items li", 10)
        .refresh()
        .assert_count("#items li", 5)
        .assert_title("Feed (5)")
        .await;
}

#[laravel::test]
async fn the_text_getter_waits_for_the_items(app: Application) {
    let page = app.visit("/feed?ms=1000").await;
    let first = page.text("#items li").await;

    assert_eq!(first, "Item 1");
}
