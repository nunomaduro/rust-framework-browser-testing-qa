//! `wait_for_network_idle` after each kind of request the feed makes. Every test reads the page or
//! the server once, right after the wait returns, so a wait that returned early fails.

use std::time::Instant;

use crate::support::*;

#[laravel::test]
async fn one_request_is_done_when_the_wait_returns(app: Application) {
    let feed = paged_feed(&app);
    feed.slow_down("posts", 400);

    let page = app.visit("/").assert_count(".post", 6).await;
    page.press("Load more").wait_for_network_idle().await;

    assert_eq!(page.script::<usize>("document.querySelectorAll('.post').length").await, 12);
    assert_eq!(feed.served("posts"), 1);
    assert_eq!(page.script::<String>("document.querySelector('#feed-status')?.textContent.trim() ?? ''").await, "");
}

#[laravel::test]
async fn a_request_that_takes_two_seconds_is_waited_for(app: Application) {
    let feed = paged_feed(&app);
    feed.slow_down("posts", 2000);

    let page = app.visit("/").await;
    let started = Instant::now();
    page.press("Load more").wait_for_network_idle().await;

    assert_eq!(page.script::<usize>("document.querySelectorAll('.post').length").await, 12);
    assert!(started.elapsed().as_millis() >= 2000, "the wait took {:?}", started.elapsed());
}

/// The lightbox asks for the post, then loads its photo, then asks for two comments, then reports
/// that it opened. Each step starts when the one before it ends.
#[laravel::test]
async fn a_chain_of_requests_ends_with_its_beacon(app: Application) {
    let feed = app.swap(Feed::default());
    let photos = app.swap(Photos::default());
    for route in ["details", "preview", "beacons"] {
        feed.slow_down(route, 300);
    }
    photos.slow_down("dunes-30.svg", 400);

    let page = app.visit("/").await;
    page.click("[data-test=post-30] .photo").wait_for_network_idle().await;

    assert_eq!(page.attribute("#lightbox", "data-state").await.as_deref(), Some("ready"));
    // The feed's own copies of the photo are smaller, so this one came from the server just now...
    let large: Vec<u32> = page
        .script("(() => { const image = document.querySelector('#lightbox-image'); return [Number(image.complete), image.naturalWidth]; })()")
        .await;
    assert_eq!(large, [1, 1200]);
    assert_eq!(page.script::<usize>("document.querySelectorAll('#lightbox-comments li').length").await, 2);
    assert_eq!(feed.beacons("lightbox").len(), 1);
    assert_eq!(feed.beacons("lightbox")[0].post, 30);
}

#[laravel::test]
async fn an_xml_http_request_is_waited_for(app: Application) {
    let feed = app.swap(Feed::default());
    feed.slow_down("saves", 1500);

    let page = app.visit("/").await;
    page.click("@save-29").assert_see_in("@save-29", "Saving…").wait_for_network_idle().await;

    assert_eq!(feed.saved(), [29]);
    assert_eq!(page.script::<String>("document.querySelector('[data-test=save-29]')?.textContent.trim() ?? ''").await, "Saved");
}

#[laravel::test]
async fn a_request_that_fails_with_a_500_ends_the_wait(app: Application) {
    let feed = paged_feed(&app);
    feed.slow_down("posts", 600);
    feed.fail("posts", 1);

    let page = app.visit("/").await;
    page.press("Load more").wait_for_network_idle().await;

    assert_eq!(page.script::<String>("document.querySelector('#feed-status')?.textContent.trim() ?? ''").await, "Failed to load more photos.");
    assert_eq!(page.script::<usize>("document.querySelectorAll('.post').length").await, 6);

    // The driver counts requests again after a failure...
    page.press("Load more").wait_for_network_idle().await;
    assert_eq!(page.script::<usize>("document.querySelectorAll('.post').length").await, 12);
}

#[laravel::test]
async fn an_aborted_request_ends_the_wait_at_once(app: Application) {
    let feed = paged_feed(&app);
    feed.slow_down("posts", 4000);

    let page = app.visit("/").await;
    let started = Instant::now();
    page.press("Load more").press("Cancel").wait_for_network_idle().await;

    assert!(started.elapsed().as_millis() < 3000, "the wait took {:?}", started.elapsed());
    assert_eq!(page.script::<String>("document.querySelector('#feed-status')?.textContent.trim() ?? ''").await, "Cancelled.");
    assert_eq!(page.script::<usize>("document.querySelectorAll('.post').length").await, 6);

    feed.slow_down("posts", 0);
    page.press("Load more").wait_for_network_idle().await;
    assert_eq!(page.script::<usize>("document.querySelectorAll('.post').length").await, 12);
}

/// The browser keeps the trending tags for a minute, so the second request never reaches the server.
#[laravel::test]
async fn an_answer_from_the_browsers_cache_is_waited_for(app: Application) {
    let feed = app.swap(Feed::default());
    feed.slow_down("posts", 300);

    let page = app.visit("/").assert_data_attribute("#trending", "loads", "1").await;
    page.press("Refresh").wait_for_network_idle().await;

    assert_eq!(page.attribute("#trending", "data-loads").await.as_deref(), Some("2"));
    assert_eq!(page.script::<String>("document.querySelector('#feed-status')?.textContent.trim() ?? ''").await, "Up to date.");
    assert_eq!(feed.served("trending"), 1);
}

/// A new author's picture is at `/avatars/gus`, which redirects to the photo.
#[laravel::test]
async fn a_photo_behind_a_redirect_is_waited_for(app: Application) {
    let feed = paged_feed(&app);
    let photos = app.swap(Photos::default());
    feed.edit(22, |post| post.author = "gus".to_owned());
    photos.slow_down("avatar-gus.svg", 900);

    let page = app.visit("/").await;
    page.press("Load more").wait_for_network_idle().await;

    assert_eq!(photos.served("avatar-gus.svg"), 1);
    let has_loaded: bool = page
        .script("(() => { const image = document.querySelector('feed-avatar[user=gus]').shadowRoot.querySelector('img'); return image.complete && image.naturalWidth === 96; })()")
        .await;
    assert!(has_loaded);
}

/// Sharing posts JSON to the statistics subdomain, so the browser sends an `OPTIONS` request first.
#[laravel::test]
async fn a_preflighted_request_to_a_subdomain_is_waited_for(app: Application) {
    let feed = app.swap(Feed::default());
    feed.slow_down("events", 700);

    let page = app.visit("/").await;
    page.click("@share-30").wait_for_network_idle().await;

    assert_eq!(feed.events(), ["share:30"]);
    assert_eq!(page.script::<String>("document.querySelector('[data-test=share-30]')?.textContent.trim() ?? ''").await, "Shared");
}

/// The share card is a canvas, read back with `fetch` from a `data:` URL and shown from a `blob:` URL.
#[laravel::test]
async fn data_and_blob_urls_dont_keep_the_page_busy(app: Application) {
    app.swap(Feed::default());

    let page = app.visit("/").await;
    page.click("[data-test=post-30] .photo")
        .assert_data_attribute("#lightbox", "state", "ready")
        .press("Make a share card")
        .wait_for_network_idle()
        .await;

    let card: Vec<String> = page
        .script("(() => { const card = document.querySelector('#share-card'); return [card.src.slice(0, 5), String(card.complete), String(card.naturalWidth)]; })()")
        .await;
    assert_eq!(card, ["blob:", "true", "400"]);
}

#[laravel::test]
async fn a_download_in_a_worker_is_waited_for(app: Application) {
    app.swap(Feed::default());
    let photos = app.swap(Photos::default());
    photos.slow_down("dunes-30.svg", 1500);

    let page = app.visit("/").await;
    page.click("[data-test=post-30] .photo")
        .assert_data_attribute("#lightbox", "state", "ready")
        .press("View in HD")
        .wait_for_network_idle()
        .await;

    assert_eq!(page.attribute("#lightbox", "data-quality").await.as_deref(), Some("hd"));
}

/// The documented use: without the wait, `assert_dont_see` passes while the request is on its way.
#[laravel::test]
async fn the_idle_wait_makes_assert_dont_see_mean_something(app: Application) {
    let feed = app.swap(Feed::default());
    feed.slow_down("posts", 800);
    feed.fail("posts", 1);

    let page = app.visit("/").await;
    page.press("Refresh").assert_dont_see("Failed").await;
    page.wait_for_network_idle().assert_see("Failed to refresh.").await;

    page.press("Refresh").wait_for_network_idle().assert_dont_see("Failed").assert_see("Up to date.").await;
}

/// A busy feed is asked again 2 seconds later, which is longer than the 500 milliseconds of quiet
/// that the wait needs. Nothing tells the wait that a timer is about to send a request.
#[laravel::test]
async fn the_wait_ends_before_a_retry_that_a_timer_sends_later(app: Application) {
    let feed = paged_feed(&app);
    feed.fail("posts-busy", 1);

    let page = app.visit("/").await;
    page.press("Load more").wait_for_network_idle().await;

    assert_eq!(page.script::<String>("document.querySelector('#feed-status')?.textContent.trim() ?? ''").await, "The feed is busy. Trying again…");
    assert_eq!(page.script::<usize>("document.querySelectorAll('.post').length").await, 6);

    page.assert_count(".post", 12).await;
}

/// Whether the failure says "keeps sending requests" or names the poll as one that "hasn't finished"
/// depends on whether a poll is on its way when the 5 seconds end.
#[laravel::test]
#[should_panic(expected = "expected the network to be idle, but")]
async fn a_feed_that_polls_five_times_a_second_is_never_idle(app: Application) {
    let feed = app.swap(Feed::default());
    feed.configure(|settings| settings.poll_every_ms = 200);

    app.visit("/").wait_for_network_idle().await;
}
