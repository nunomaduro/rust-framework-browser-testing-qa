//! A post's page: comments that stream in, a long poll, an event stream, and embeds.

use std::time::Instant;

use crate::support::*;

/// 8 comments, 250 milliseconds apart.
fn slow_comments(app: &Application) -> std::sync::Arc<Feed> {
    let feed = app.swap(Feed::default());
    feed.discuss(3, 5);
    feed.slow_down("comments", 250);

    feed
}

#[laravel::test]
async fn a_body_that_streams_for_two_seconds_is_waited_for(app: Application) {
    let feed = slow_comments(&app);

    let started = Instant::now();
    let page = app.visit("/posts/3").wait_for_network_idle().await;

    assert_eq!(page.script::<usize>("document.querySelectorAll('.comment').length").await, 8);
    assert_eq!(page.script::<String>("document.querySelector('#comments-status')?.textContent.trim() ?? ''").await, "8 comments");
    assert_eq!(feed.served("comments:3"), 1);
    assert!(started.elapsed().as_millis() >= 2000, "the wait took {:?}", started.elapsed());
}

#[laravel::test]
async fn navigate_refresh_and_back_each_start_the_count_again(app: Application) {
    let feed = slow_comments(&app);
    feed.discuss(4, 5);

    let page = app.visit("/explore").await;
    page.navigate("/posts/3").wait_for_network_idle().await;
    assert_eq!(page.script::<usize>("document.querySelectorAll('.comment').length").await, 8);

    page.refresh().wait_for_network_idle().await;
    assert_eq!(page.script::<usize>("document.querySelectorAll('.comment').length").await, 8);
    assert_eq!(feed.served("comments:3"), 2);

    // Leave while the next post's comments are still arriving, which nothing reports the end of, and
    // come back to them...
    page.navigate("/posts/4").assert_visible(".comment").navigate("/explore").wait_for_network_idle().await;
    assert_eq!(page.url().await, "http://localhost/explore");

    page.back().wait_for_network_idle().await;
    assert_eq!(page.url().await, "http://localhost/posts/4");
    assert_eq!(page.script::<usize>("document.querySelectorAll('.comment').length").await, 8);
}

#[laravel::test]
async fn a_stream_that_the_server_cuts_ends_the_wait(app: Application) {
    let feed = slow_comments(&app);
    feed.fail("comments-cut", 1);

    let page = app.visit("/posts/3").wait_for_network_idle().await;

    assert_eq!(page.script::<String>("document.querySelector('#comments-status')?.textContent.trim() ?? ''").await, "Comments were interrupted.");
    assert_eq!(page.script::<usize>("document.querySelectorAll('.comment').length").await, 2);
}

#[laravel::test]
async fn a_stream_that_the_reader_cancels_ends_the_wait(app: Application) {
    let feed = slow_comments(&app);
    feed.slow_down("comments", 400);

    let page = app.visit("/posts/3").assert_visible(".comment").await;
    page.press("Stop").wait_for_network_idle().await;

    let shown = page.script::<usize>("document.querySelectorAll('.comment').length").await;
    assert_eq!(page.script::<String>("document.querySelector('#comments-status')?.textContent.trim() ?? ''").await, format!("Stopped after {shown} comments."));
    assert!(shown < 8, "{shown} comments arrived");
    assert_eq!(feed.served("comments:3"), 0);
}

/// An event stream stays open for as long as the page does, so the wait leaves it out.
#[laravel::test]
async fn an_open_event_stream_doesnt_keep_the_page_busy(app: Application) {
    app.swap(Feed::default());

    let page = app.visit("/posts/3").wait_for_network_idle().await;
    page.press("Watch live").assert_see("watching").wait_for_network_idle().await;

    let updates: u32 = page.script("Number(document.querySelector('#viewers').dataset.updates)").await;
    page.assert_script(&format!("Number(document.querySelector('#viewers').dataset.updates) > {updates}"), true).await;
}

#[laravel::test]
#[should_panic(expected = "expected the network to be idle, but `http://localhost/posts/3/replies` hasn't finished")]
async fn a_long_poll_fails_the_wait_by_name(app: Application) {
    app.swap(Feed::default());

    app.visit("/posts/3").press("Notify me of replies").wait_for_network_idle().await;
}

/// The sponsor's card is a page on another subdomain, with a photo of its own.
#[laravel::test]
async fn a_frame_from_a_subdomain_and_its_photo_are_waited_for(app: Application) {
    app.swap(Feed::default());
    let photos = app.swap(Photos::default());
    photos.slow_down("sponsor.svg", 900);

    let page = app.visit("/posts/3").wait_for_network_idle().await;
    page.press("Show sponsor").wait_for_network_idle().await;

    assert_eq!(photos.served("sponsor.svg"), 1);
    assert_eq!(page.attribute("#sponsor", "src").await.as_deref(), Some("http://ads.localhost/embeds/sponsor"));
}

/// A click on a link that downloads sends a request for a page that never opens.
#[laravel::test]
async fn a_download_doesnt_leave_a_request_behind(app: Application) {
    let feed = app.swap(Feed::default());

    let page = app.visit("/posts/3").wait_for_network_idle().await;
    page.click("Download original").wait_for_network_idle().assert_path_is("/posts/3").await;

    assert_eq!(feed.served("original:3"), 1);
}

/// The page reports that the reader left as it unloads, and nothing tells the driver how that ended.
#[laravel::test]
async fn a_beacon_sent_while_leaving_doesnt_keep_the_next_page_busy(app: Application) {
    let feed = app.swap(Feed::default());
    feed.slow_down("beacons", 300);

    let page = app.visit("/posts/3").wait_for_network_idle().await;
    page.click("Back to the feed").assert_path_is("/").wait_for_network_idle().await;

    let left = feed.beacons("leave");
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].post, 3);
}
