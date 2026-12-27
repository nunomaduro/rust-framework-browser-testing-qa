//! What the browser keeps: pages with an `ETag`, `Cache-Control`, or `Expires`, the page behind
//! `back()`, and cookies with a lifetime, with the application's clock moved away from the browser's.

use crate::support::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn a_reload_of_a_page_with_an_etag_is_answered_with_304(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/changelog").await;

    page.refresh()
        .assert_see("Webhooks retry for 3 days")
        .assert_title("Changelog")
        .await;
    // `no-cache` makes the browser ask before each use, also for a plain navigation and a link...
    page.navigate("/changelog")
        .click("Changelog")
        .assert_see("Idempotency keys on every POST")
        .await;

    let seen = portal.seen("/changelog");
    assert_eq!(
        seen.iter().map(|seen| seen.status).collect::<Vec<_>>(),
        [200, 304, 304, 304]
    );
    assert_eq!(seen[0].header("if-none-match"), None);
    assert!(seen[1].header("if-none-match").is_some_and(|tag| tag.starts_with('"')));
    // Only the reload says that it wants a fresh copy...
    assert_eq!(
        seen.iter().map(|seen| seen.header("cache-control")).collect::<Vec<_>>(),
        [None, Some("max-age=0"), None, None]
    );
    // The page can't tell: the browser reports the status of the copy it kept...
    assert_eq!(page.script::<u16>("performance.getEntriesByType('navigation')[0].responseStatus").await, 200);
}

#[laravel::test]
async fn a_fresh_page_is_opened_again_without_a_request(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/pricing").assert_see_in("#served", "1").await;

    page.navigate("/pricing")
        .assert_see_in("#served", "1")
        .click("Current")
        .assert_see_in("#served", "1")
        .await;
    assert_eq!(portal.statuses("/pricing"), [200]);

    // A reload asks the server, whatever `max-age` says...
    page.refresh().assert_see_in("#served", "2").await;
    assert_eq!(portal.statuses("/pricing"), [200, 200]);
}

#[laravel::test]
async fn a_page_with_no_store_is_asked_for_every_time(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/pricing/live").assert_see_in("#served", "1").await;

    page.navigate("/pricing/live")
        .assert_see_in("#served", "2")
        .click("Live")
        .assert_see_in("#served", "3")
        .await;
    page.click("Changelog")
        .assert_path_is("/changelog")
        .back()
        .assert_path_is("/pricing/live")
        .assert_see_in("#served", "4")
        .await;

    assert_eq!(portal.statuses("/pricing/live"), [200, 200, 200, 200]);
}

#[laravel::test]
async fn back_rebuilds_a_page_from_the_cache_with_its_fields_but_not_its_scripts_state(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app
        .visit("/pricing")
        .fill("volume", "7000")
        .assert_see_in("#estimate", "$14")
        .await;
    assert!(page.script::<u32>("window.estimates").await > 0);

    page.click("Changelog")
        .assert_path_is("/changelog")
        .back()
        .assert_path_is("/pricing")
        .await;

    // No request left, and the browser put the field's value back...
    assert_eq!(portal.statuses("/pricing"), [200]);
    page.assert_value("volume", "7000").await;
    // ...but the page ran its scripts again, and no `input` event told them about the value...
    assert_eq!(page.script::<u32>("window.estimates").await, 0);
    page.assert_see_in("#estimate", "$0").await;
}

#[laravel::test]
async fn back_to_a_page_without_cache_headers_makes_no_request_either(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/").click("#refresh").assert_see_in("#refreshes", "1").await;

    page.click("Changelog")
        .assert_path_is("/changelog")
        .back()
        .assert_path_is("/")
        .await;

    assert_eq!(portal.statuses("/"), [200]);
    page.assert_see_in("#refreshes", "0")
        .forward()
        .assert_path_is("/changelog")
        .await;
    assert_eq!(portal.statuses("/changelog"), [200]);
}

#[laravel::test]
async fn expires_from_an_application_in_the_past_is_stale_on_arrival(app: Application) {
    let portal = app.swap(Portal::default());
    app.travel_to(Timestamp::now() + (-400 * 24).hours());

    // The page is fresh for an hour by the application's clock, which is a year behind the browser's...
    let page = app.visit("/pricing/archive").assert_see_in("#served", "1").await;
    page.navigate("/pricing/archive").assert_see_in("#served", "2").await;

    assert_eq!(portal.statuses("/pricing/archive"), [200, 200]);
}

#[laravel::test]
async fn expires_from_an_application_in_the_future_outlives_its_hour(app: Application) {
    let portal = app.swap(Portal::default());
    app.travel_to(Timestamp::now() + (400 * 24).hours());
    let page = app.visit("/pricing/archive").assert_see_in("#served", "1").await;

    // Two hours later by the application's clock, the browser still thinks the page is fresh...
    app.travel(2.hours());
    page.navigate("/pricing/archive").assert_see_in("#served", "1").await;

    assert_eq!(portal.statuses("/pricing/archive"), [200]);
}

#[laravel::test]
async fn a_cookie_that_expires_by_a_clock_in_the_past_is_dropped_and_max_age_is_kept(app: Application) {
    app.travel_to(Timestamp::now() + (-400 * 24).hours());
    let page = app
        .visit("/preferences")
        .assert_see_in("#theme", "light")
        .assert_see_in("#banner", "shown")
        .await;

    page.press("Use the dark theme and hide the banner")
        .assert_path_is("/preferences")
        .await;

    // `Max-Age` counts from when the browser got the cookie. `Expires` is a date, which was long ago...
    page.assert_see_in("#theme", "dark")
        .assert_see_in("#banner", "shown")
        .await;
    page.refresh()
        .assert_see_in("#theme", "dark")
        .assert_see_in("#banner", "shown")
        .await;
    // The page's own clock never moved...
    let years_apart: i32 = page
        .script("new Date().getFullYear() - Number(document.getElementById('today').textContent.slice(0, 4))")
        .await;
    assert!((1..=2).contains(&years_apart), "{years_apart} years apart");
}

#[laravel::test]
async fn travel_doesnt_age_the_cookies_that_the_browser_keeps(app: Application) {
    let page = app
        .visit("/preferences")
        .press("Use the dark theme and hide the banner")
        .assert_see_in("#theme", "dark")
        .await;
    let today = page.text("#today").await;

    // The theme lasts 30 days and the banner stays away for 7, and the browser counts neither of these 60...
    app.travel(60.days());
    page.refresh()
        .assert_see_in("#theme", "dark")
        .assert_see_in("#banner", "dismissed")
        .await;

    assert_ne!(page.text("#today").await, today);
}
