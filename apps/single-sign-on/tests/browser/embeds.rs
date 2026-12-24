//! What a page of the application embeds from Acme Help: a widget in a frame, and an API that the
//! page's scripts call across origins.

use std::time::{Duration, Instant};

use crate::support::*;

#[laravel::test]
async fn the_help_widget_sizes_its_frame_from_another_origin(app: Application) {
    let outside = outside(&app);

    let page = app.visit("/").await;
    sign_in(&page, ADA)
        .assert_see_in("#help-state", "Help is ready with 3 topics.")
        .assert_attribute("#help", "src", &outside.help_url("/widget"))
        .assert_script("document.getElementById('help').contentDocument", ())
        .await;
    let short: u32 =
        page.attribute("#help", "height").await.and_then(|height| height.parse().ok()).expect("the frame has a height");

    page.press("Show more topics").assert_see_in("#help-state", "Help is ready with 8 topics.").await;
    let tall: u32 =
        page.attribute("#help", "height").await.and_then(|height| height.parse().ok()).expect("the frame has a height");
    assert_eq!(tall - short, 5 * 24);

    // The topics are in the widget's document, which the page's own assertions don't read...
    page.assert_dont_see("Inviting your team").assert_no_smoke().assert_no_console_logs().await;
}

#[laravel::test]
#[should_panic(
    expected = "the frame `#help` shows a page of another origin, or is sandboxed, and a test can only reach inside a page of its own origin"
)]
async fn steps_cant_reach_inside_the_help_widget(app: Application) {
    let _outside = outside(&app);

    let page = app.visit("/").await;
    sign_in(&page, ADA)
        .assert_see_in("#help-state", "Help is ready with 3 topics.")
        .within_frame("#help", |frame| frame.press("Contact support"))
        .await;
}

#[laravel::test]
async fn a_script_reads_what_the_api_shares(app: Application) {
    let outside = outside(&app);

    app.visit("/status")
        .press("Check the services")
        .assert_see_in("#services", "Projects: operational, Notifications: degraded")
        .assert_no_console_logs()
        .assert_no_javascript_errors()
        .await;

    let asked = &outside.calls(Party::Help, "/api/status")[0];
    assert_eq!(asked.header("origin"), Some("http://localhost"));
    assert_eq!(asked.header("cookie"), None);
}

#[laravel::test]
async fn a_script_that_handles_a_blocked_answer_leaves_no_javascript_error(app: Application) {
    let outside = outside(&app);

    app.visit("/status")
        .press("Load the incident log")
        .assert_see_in("#incidents", "The incident log isn't available: Failed to fetch")
        .assert_no_javascript_errors()
        .await;

    // The server answered. The browser kept the answer from the page...
    assert_eq!(outside.methods(Party::Help, "/api/incidents"), ["GET"]);
}

/// The browser writes "Access to fetch at ... has been blocked by CORS policy" to its console.
#[laravel::test]
#[ignore = "framework bug: `assert_no_console_logs` passes over what the browser itself writes to the console; see README"]
#[should_panic(expected = "blocked by CORS policy")]
async fn a_blocked_answer_is_in_the_console(app: Application) {
    let _outside = outside(&app);

    app.visit("/status")
        .press("Load the incident log")
        .assert_see_in("#incidents", "The incident log isn't available")
        .assert_no_console_logs()
        .await;
}

#[laravel::test]
#[should_panic(expected = "expected no JavaScript errors, but found 1:\n  - TypeError: Failed to fetch")]
async fn a_script_that_ignores_a_blocked_answer_fails_the_check_for_javascript_errors(app: Application) {
    let _outside = outside(&app);

    app.visit("/status")
        .press("Load the roadmap")
        .wait_for_network_idle()
        .assert_see_in("#roadmap", "Loading…")
        .assert_no_javascript_errors()
        .await;
}

#[laravel::test]
async fn a_script_asks_before_it_sends_json_to_the_api(app: Application) {
    let outside = outside(&app);

    app.visit("/status")
        .fill("Note for support", "The export takes a minute")
        .press("Send the note")
        .assert_see_in("#note-state", "Support has your note: The export takes a minute")
        .assert_no_javascript_errors()
        .await;

    assert_eq!(outside.methods(Party::Help, "/api/notes/1"), ["OPTIONS", "PUT"]);
    assert_eq!(outside.notes(), ["The export takes a minute"]);
    let calls = outside.calls(Party::Help, "/api/notes/1");
    assert_eq!(calls[0].header("access-control-request-method"), Some("PUT"));
    assert_eq!(calls[0].header("access-control-request-headers"), Some("content-type,x-workbench-version"));
    assert_eq!(calls[1].header("x-workbench-version"), Some("7"));
}

/// Acme Help's cookie is `SameSite=Lax`, so a script's request carries it only from the same site.
async fn the_help_centers_visitor(app: Application, host: &str, shown: &str) {
    let outside = outside_at(&app, host);

    let page = app
        .visit("/status")
        .press("Show my help center visitor")
        .assert_see_in("#visitor", "No visitor yet.")
        .click("Open the help center")
        .assert_url_is(&outside.help_url(""))
        .assert_see_in("#visitor", "You're visitor-1.")
        .click("Back to Workbench")
        .assert_url_is("http://localhost/status")
        .press("Show my help center visitor")
        .assert_see_in("#visitor", shown)
        .assert_no_javascript_errors()
        .await;

    // The help center's own page gets its cookie either way...
    page.back()
        .assert_see_in("#visitor", "You're visitor-1.")
        .refresh()
        .assert_see_in("#visitor", "You're visitor-1.")
        .await;
}

cases!(the_help_centers_visitor {
    a_script_sends_no_lax_cookie_to_another_site: ("127.0.0.1", "No visitor yet."),
    a_script_sends_the_lax_cookie_to_another_port_of_localhost: ("localhost", "Visitor visitor-1"),
});

#[laravel::test]
async fn the_network_is_idle_after_the_last_answer_from_another_origin(app: Application) {
    let outside = outside(&app);

    let page = app.visit("/status").await;
    let started = Instant::now();
    page.press("Load the uptime history").wait_for_network_idle().await;

    // The answers took 750, 1050, and 1200 milliseconds, and nothing waited for them but the network...
    assert_eq!(page.text("#history").await, "March: 99.9%January: 99.9%February: 99.9%");
    assert!(started.elapsed() >= Duration::from_millis(1200));
    assert_eq!(outside.calls(Party::Help, "/api/uptime/February").len(), 1);
}

#[laravel::test]
async fn a_script_reads_megabytes_from_another_origin(app: Application) {
    let _outside = outside(&app);

    app.visit("/status")
        .press("Export the audit log")
        .assert_see_in("#export", &format!("{AUDIT_SIZE} entries, ending with project.updated.{AUDIT_SIZE}"))
        .wait_for_network_idle()
        .assert_no_javascript_errors()
        .await;
}
