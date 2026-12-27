//! Likes: the count changes before the server answers, and goes back when the server says no.

use crate::support::*;

#[laravel::test]
async fn a_like_shows_before_the_server_has_it(app: Application) {
    let feed = app.swap(Feed::default());
    feed.slow_down("likes", 2500);

    let page = app.visit("/").await;
    page.click("@like-30").assert_see_in("@like-30", "1").assert_aria_attribute("@like-30", "pressed", "true").await;
    assert_eq!(feed.likes(30), 0);

    page.wait_for_network_idle().await;
    assert_eq!(feed.likes(30), 1);
    assert_eq!(page.script::<String>("document.querySelector('[data-test=like-30] .count')?.textContent.trim() ?? ''").await, "1");
    assert_eq!(feed.beacons("like").len(), 1);
}

#[laravel::test]
async fn a_like_that_the_server_refuses_goes_back(app: Application) {
    let feed = app.swap(Feed::default());
    feed.edit(30, |post| post.likes = 4);
    feed.slow_down("likes", 2000);
    feed.fail("likes", 1);

    let page = app.visit("/").await;
    page.click("@like-30").assert_see_in("@like-30", "5").wait_for_network_idle().await;

    assert_eq!(page.script::<String>("document.querySelector('[data-test=like-30] .count')?.textContent.trim() ?? ''").await, "4");
    assert_eq!(page.attribute("[data-test=like-30]", "aria-pressed").await.as_deref(), Some("false"));
    assert_eq!(page.script::<String>("document.querySelector('#toast')?.textContent.trim() ?? ''").await, "Likes are closed for this post.");
    assert_eq!(feed.likes(30), 4);

    // The next click reaches the server, which takes it this time...
    feed.slow_down("likes", 0);
    page.click("@like-30").wait_for_network_idle().await;
    assert_eq!(feed.likes(30), 5);
}

#[laravel::test]
async fn a_double_click_counts_once(app: Application) {
    let feed = app.swap(Feed::default());
    feed.slow_down("likes", 600);

    let page = app.visit("/").await;
    page.double_click("@like-29").wait_for_network_idle().await;

    assert_eq!(feed.likes(29), 1);
    assert_eq!(feed.served("like:29"), 1);
    assert_eq!(page.script::<String>("document.querySelector('[data-test=like-29] .count')?.textContent.trim() ?? ''").await, "1");
    assert_eq!(page.attribute("[data-test=like-29]", "aria-pressed").await.as_deref(), Some("true"));
}

#[laravel::test]
async fn one_readers_like_reaches_another_with_the_next_poll(app: Application) {
    let feed = app.swap(Feed::default());
    feed.configure(|settings| settings.poll_every_ms = 400);

    let ada = app.visit("/").await;
    let chen = app.visit("/").await;

    ada.click("@like-27").assert_see_in("@like-27", "1").await;
    chen.assert_see_in("@like-27", "1")
        .assert_aria_attribute("@like-27", "pressed", "false")
        .click("@like-27")
        .assert_see_in("@like-27", "2")
        .await;
    ada.assert_see_in("@like-27", "2").assert_aria_attribute("@like-27", "pressed", "true").await;

    assert_eq!(feed.likes(27), 2);
}
