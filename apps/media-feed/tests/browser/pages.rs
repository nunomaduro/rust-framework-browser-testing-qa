//! The idle wait across tabs and frames, where each tab counts its own requests.

use crate::support::*;

#[laravel::test]
async fn a_tab_that_a_click_opened_counts_its_own_requests(app: Application) {
    let feed = app.swap(Feed::default());
    feed.discuss(28, 5);
    feed.slow_down("comments", 250);

    let page = app.visit("/").await;
    page.click("@open-28").wait_for_network_idle().assert_tab_count(2).await;

    assert_eq!(page.url().await, "http://localhost/posts/28");
    assert_eq!(page.script::<usize>("document.querySelectorAll('.comment').length").await, 8);
    assert_eq!(feed.served("comments:28"), 1);
}

/// The second tab waits for a reply for as long as it's open, which is no business of the first.
#[laravel::test]
async fn a_busy_tab_doesnt_keep_another_tab_busy(app: Application) {
    let feed = paged_feed(&app);
    feed.slow_down("posts", 400);

    let page = app.visit("/").await;
    page.click("@open-28")
        .assert_count(".comment", 3)
        .press("Notify me of replies")
        .assert_see("Waiting for replies…")
        .switch_to_tab(0)
        .press("Load more")
        .wait_for_network_idle()
        .await;

    assert_eq!(page.url().await, "http://localhost/");
    assert_eq!(page.script::<usize>("document.querySelectorAll('.post').length").await, 12);

    // A reply ends the second tab's request, and then that tab is idle too...
    feed.discuss(28, 1);
    page.switch_to_tab(1).assert_count(".comment", 4).wait_for_network_idle().await;
    assert_eq!(page.script::<String>("document.querySelector('#notify')?.textContent.trim() ?? ''").await, "Notify me of replies");
}

#[laravel::test]
async fn a_request_from_inside_a_frame_is_waited_for(app: Application) {
    let feed = app.swap(Feed::default());
    feed.slow_down("directions", 700);

    let page = app.visit("/explore").await;
    page.wait_for_network_idle()
        .execute("document.querySelector('#map').contentDocument.querySelector('#directions').click()")
        .wait_for_network_idle()
        .await;

    let route: String =
        page.script("document.querySelector('#map').contentDocument.querySelector('#route').textContent").await;
    assert_eq!(route, "11 min walk");
    assert_eq!(feed.served("directions:1"), 1);
}
