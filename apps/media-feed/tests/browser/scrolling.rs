//! Clicks on targets that have to scroll into view first, and what scrolling makes the feed do.

use std::time::Instant;

use crate::support::*;

const TOP_OF: &str = "((selector) => Math.round(document.querySelector(selector).getBoundingClientRect().top))";

#[laravel::test]
async fn a_click_reaches_a_post_far_down_the_page(app: Application) {
    let feed = paged_feed(&app);

    let page = app.visit("/").await;
    assert!(page.script::<i32>(&format!("{TOP_OF}('[data-test=like-25]')")).await > 3000);
    page.click("@like-25").assert_see_in("@like-25", "1").await;

    assert_eq!(feed.likes(25), 1);
    assert_eq!(feed.total_likes(), 1);
}

/// The button is in the window, but the sticky header is over it.
#[laravel::test]
async fn a_click_reaches_a_button_under_the_sticky_header(app: Application) {
    let feed = app.swap(Feed::default());

    let page = app.visit("/").assert_data_attribute("#trending", "loads", "1").await;
    page.execute(
        "window.scrollTo(0, document.querySelector('[data-test=like-29]').getBoundingClientRect().top + scrollY - 20)",
    )
    .assert_script(&format!("{TOP_OF}('[data-test=like-29]')"), 20)
    .click("@like-29")
    .assert_see_in("@like-29", "1")
    .await;

    assert_eq!(feed.likes(29), 1);
    assert_eq!(feed.total_likes(), 1);
    assert!(page.script::<i32>(&format!("{TOP_OF}('[data-test=like-29]')")).await > 56);
}

/// The comments scroll inside their own box, which is itself below the window.
#[laravel::test]
async fn a_click_reaches_a_comment_at_the_end_of_its_scrolling_list(app: Application) {
    let feed = app.swap(Feed::default());
    feed.discuss(3, 40);
    let last = feed.comments(3).last().expect("the post has comments").id;

    let page = app.visit("/posts/3").assert_count(".comment", 43).await;
    page.click(&format!("@heart-{last}")).assert_see_in(&format!("@heart-{last}"), "1").await;

    assert_eq!(feed.comment(last).map(|comment| comment.likes), Some(1));
    assert!(page.script::<f64>("document.querySelector('#comments').scrollTop").await > 1000.0);
}

/// Both rows scroll sideways and snap: the stories to the start of an item, the photos to its center.
#[laravel::test]
async fn a_click_reaches_the_end_of_a_row_that_snaps(app: Application) {
    app.swap(Feed::default());

    let page = app.visit("/").await;
    page.click("@story-19").assert_path_is("/posts/19").await;

    page.click("@related-10").assert_path_is("/posts/10").assert_see("Morning at the dunes, no. 10").await;
}

#[laravel::test]
async fn scrolling_to_the_end_loads_the_next_page(app: Application) {
    let feed = app.swap(Feed::default());

    let page = app.visit("/").assert_count(".post", 6).await;
    page.execute("window.scrollTo(0, document.body.scrollHeight)")
        .assert_count(".post", 12)
        .wait_for_network_idle()
        .assert_no_broken_images()
        .await;

    assert_eq!(feed.served("posts"), 1);
    assert_eq!(page.attribute("#posts", "data-next").await.as_deref(), Some("19"));
}

/// The click scrolls the last post to the middle of the window, which brings the end of the list in.
#[laravel::test]
async fn a_click_on_the_last_post_loads_the_next_page(app: Application) {
    let feed = app.swap(Feed::default());

    let page = app.visit("/").await;
    page.click("@like-25").assert_count(".post", 12).assert_see_in("@like-25", "1").await;

    assert_eq!(feed.likes(25), 1);
    assert_eq!(feed.total_likes(), 1);
}

/// The browser reloads the page it goes back to, and scrolls it to where the reader was.
#[laravel::test]
async fn back_returns_to_the_tile_the_reader_left_from(app: Application) {
    app.swap(Feed::default());

    let page = app.visit("/explore").await;
    page.click("@tile-4").assert_path_is("/posts/4").await;
    page.back()
        .assert_path_is("/explore")
        .assert_script(
            &format!("(() => {{ const top = {TOP_OF}('[data-test=tile-4]'); return top >= 56 && top < 720; }})()"),
            true,
        )
        .await;
}

/// The map loads once the test scrolls to it, which takes a second. The wait for an idle network covers
/// both its page and the request that its button sends.
#[laravel::test]
async fn a_lazy_frame_that_was_scrolled_to_is_waited_for(app: Application) {
    let feed = app.swap(Feed::default());
    feed.slow_down("map", 1000);

    let page = app.visit("/posts/3").await;
    page.assert_script("document.querySelector('#map').contentDocument.URL", "about:blank")
        .execute("document.querySelector('#map').scrollIntoView()")
        .wait_for_network_idle()
        .execute("document.querySelector('#map').contentDocument.querySelector('#directions').click()")
        .wait_for_network_idle()
        .assert_script("document.querySelector('#map').contentDocument.querySelector('#route').textContent", "13 min walk")
        .await;

    assert_eq!(feed.served("directions:3"), 1);
}

/// The banner for new photos appears above the posts, and pressing it adds the photos above them
/// too, so each target moves down while the test is on its way to it.
#[laravel::test]
async fn clicks_land_on_posts_that_new_photos_push_down(app: Application) {
    let feed = paged_feed(&app);
    feed.configure(|settings| settings.poll_every_ms = 60);

    let page = app.visit("/").await;
    for id in [30, 29, 28, 27, 26, 25] {
        feed.publish("gus", &format!("harbor-{id}.svg"), "Just now");
        if id % 2 == 0 {
            page.assert_visible("#fresh").press("#fresh").await;
        }
        page.click(&format!("@like-{id}")).assert_see_in(&format!("@like-{id}"), "1").await;
    }

    let likes: Vec<u32> = (25..=30).map(|id| feed.likes(id)).collect();
    assert_eq!(likes, [1, 1, 1, 1, 1, 1]);
    assert_eq!(feed.total_likes(), 6);
}

/// The page reports how far the reader got 300 milliseconds after the last scroll, and shows nothing
/// when it does, so the test waits by the clock. Without the wait, the server has no report yet.
#[laravel::test]
async fn the_scroll_depth_is_reported_once_scrolling_stops(app: Application) {
    let feed = paged_feed(&app);

    let page = app.visit("/").await;
    page.execute("window.scrollTo(0, 500); setTimeout(() => window.scrollTo(0, 1500), 150)")
        .assert_script("scrollY", 1500)
        .await;
    let started = Instant::now();
    page.wait(1.seconds()).await;

    assert!(started.elapsed().as_millis() >= 1000, "the wait took {:?}", started.elapsed());
    let reports = feed.beacons("scroll");
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].value, 1500);
}
