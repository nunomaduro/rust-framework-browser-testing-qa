//! The application's own error pages, as a browser gets them: 403, 404, 419, 429, 500, and 503.

use crate::support::*;

#[laravel::test]
async fn an_unknown_address_shows_the_applications_404_page(app: Application) {
    let page = app.visit("/nowhere").await;

    page.assert_title("Page not found - Beacon")
        .assert_see_in("#error", "404 Not Found")
        .assert_see("No page or short link has this address.")
        .assert_path_is("/nowhere")
        .await;
    assert_eq!(page.script::<u16>("performance.getEntriesByType('navigation')[0].responseStatus").await, 404);

    // A handler that aborts gets the same page as no route at all...
    page.navigate("/legal/cookies")
        .assert_title("Page not found - Beacon")
        .assert_path_is("/legal/cookies")
        .await;
    assert_eq!(page.script::<u16>("performance.getEntriesByType('navigation')[0].responseStatus").await, 404);
}

#[laravel::test]
async fn a_403_page_shows_the_handlers_message(app: Application) {
    let page = app.visit("/admin").await;

    page.assert_title("Forbidden - Beacon")
        .assert_see_in("#reason", "Only Beacon staff can open the admin area.")
        .click("Status")
        .assert_path_is("/")
        .back()
        .assert_see_in("#error", "403 Forbidden")
        .await;
    assert_eq!(page.script::<u16>("performance.getEntriesByType('navigation')[0].responseStatus").await, 403);
}

#[laravel::test]
async fn a_form_sent_after_the_session_expired_gets_the_419_page(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app
        .visit("/keys")
        .press("Rotate the key")
        .assert_see("Your key was rotated.")
        .await;
    let key = page.text("#key").await;

    // The browser still has its cookie, but the application's clock is past the session's two hours...
    app.travel(3.hours());
    page.press("Rotate the key")
        .assert_title("Page expired - Beacon")
        .assert_see_in("#error", "419 Page Expired")
        .assert_path_is("/keys")
        .await;

    assert_eq!(page.script::<u16>("performance.getEntriesByType('navigation')[0].responseStatus").await, 419);
    assert_eq!(portal.statuses("/keys"), [200, 302, 200, 419]);
    // The page's link starts over, with the key of a new session...
    page.click("Open the page again")
        .assert_title("API keys")
        .assert_dont_see(&key)
        .await;
}

#[laravel::test]
async fn a_form_sent_after_signing_out_everywhere_gets_the_419_page(app: Application) {
    let page = app.visit("/keys").await;

    page.click("#sign-out")
        .assert_see_in("#signed-out", "Signed out.")
        .press("Rotate the key")
        .assert_see_in("#error", "419 Page Expired")
        .await;

    assert_eq!(page.script::<u16>("performance.getEntriesByType('navigation')[0].responseStatus").await, 419);
}

#[laravel::test]
async fn the_fourth_request_in_a_minute_gets_a_429_with_retry_after(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/explorer").await;

    for _ in 0..3 {
        page.click("#try")
            .wait_for_network_idle()
            .assert_see_in("#answer", "200 {\"plan\":\"free\",\"limit\":3}")
            .await;
    }
    page.click("#try")
        .assert_see_in("#answer", "429 {\"message\":\"Too Many Attempts.\"} retry after")
        .await;
    let answer = page.text("#answer").await;
    let seconds: u32 = answer
        .rsplit(' ')
        .next()
        .and_then(|seconds| seconds.trim_end_matches('s').parse().ok())
        .expect("seconds");
    assert!((1..=60).contains(&seconds), "{answer}");

    // The same endpoint as a page: the application's HTML view, not JSON...
    page.navigate("/api/v1/quota")
        .assert_title("Too many requests - Beacon")
        .assert_see("The free plan allows 3 requests a minute.")
        .await;
    assert_eq!(page.script::<u16>("performance.getEntriesByType('navigation')[0].responseStatus").await, 429);
    assert_eq!(portal.statuses("/api/v1/quota"), [200, 200, 200, 429, 429]);
}

#[laravel::test]
async fn a_500_page_hides_the_error_though_debug_mode_is_on(app: Application) {
    assert!(app.config().app.debug);

    let page = app.visit("/reports/ledger").await;

    page.assert_title("Something went wrong - Beacon")
        .assert_see_in("#reason", "We've been told, and we're looking into it.")
        .assert_dont_see("ledger-db-7")
        .assert_source_missing("ledger-db-7")
        .assert_source_missing("connection refused")
        .assert_no_javascript_errors()
        .await;
    assert_eq!(page.script::<u16>("performance.getEntriesByType('navigation')[0].responseStatus").await, 500);
}

#[laravel::test]
#[should_panic(expected = "Errors the application reported:\n  - connection refused by ledger-db-7.internal")]
async fn a_failed_step_on_a_500_page_reports_the_applications_error(app: Application) {
    app.visit("/reports/ledger").assert_see("Uptime report").await;
}

#[laravel::test]
async fn maintenance_mode_answers_503_until_it_ends(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/").await;

    portal.state().maintenance = true;
    page.click("Changelog")
        .assert_path_is("/changelog")
        .assert_title("Down for maintenance - Beacon")
        .assert_see_in("#error", "503 Service Unavailable")
        .await;
    assert_eq!(page.script::<u16>("performance.getEntriesByType('navigation')[0].responseStatus").await, 503);
    let retry: String = page
        .script("fetch('/changelog').then((response) => `${response.status} ${response.headers.get('Retry-After')}`)")
        .await;
    assert_eq!(retry, "503 120");

    // An error page is never kept, so a reload asks again...
    portal.state().maintenance = false;
    page.refresh()
        .assert_title("Changelog")
        .assert_see("Webhooks retry for 3 days")
        .await;
    assert_eq!(portal.statuses("/changelog"), [503, 503, 200]);
    page.back().assert_title("Beacon status").await;
}
