//! Clicks that start a navigation which ends without a new page. Each test times the click and the
//! two plain clicks after it, since a driver that waits for a page that never comes loses 5 seconds
//! on each.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::support::*;

/// Click `action`, then the plain button `button` twice, and fail when a click waits.
async fn click_then_count(page: &Page, action: &str, button: &str) {
    quickly("the click", page.click(action)).await;
    quickly("the next click", page.click(button)).await;
    quickly("the click after that", page.click(button)).await;
}

/// The same on the status page, whose "Refresh figures" button counts its clicks.
async fn act_on_the_status_page(app: &Application, action: &str) -> Page {
    let page = app.visit("/").await;
    click_then_count(&page, action, "#refresh").await;

    page.assert_see_in("#refreshes", "2").await;

    page
}

#[laravel::test]
#[ignore = "framework bug: after a navigation that commits no page, every click waits 5 seconds; see README"]
async fn a_link_answered_with_204_loads_nothing(app: Application) {
    let portal = portal(&app);

    act_on_the_status_page(&app, "@ping").await.assert_path_is("/").await;

    assert_eq!(portal.statuses("/ping"), [204]);
    assert_eq!(portal.statuses("/"), [200]);
}

#[laravel::test]
#[ignore = "framework bug: after a navigation that commits no page, every click waits 5 seconds; see README"]
async fn a_link_answered_with_205_loads_nothing(app: Application) {
    let portal = portal(&app);

    act_on_the_status_page(&app, "@reset").await.assert_path_is("/").await;

    assert_eq!(portal.statuses("/ping/reset"), [205]);
}

#[laravel::test]
#[ignore = "framework bug: after a navigation that commits no page, every click waits 5 seconds; see README"]
async fn a_form_answered_with_204_stays_on_its_page(app: Application) {
    let portal = portal(&app);

    let page = act_on_the_status_page(&app, "@acknowledge").await;

    // The page isn't reloaded, so it still shows the count it came with...
    page.assert_path_is("/").assert_see_in("#acknowledged", "0").await;
    assert_eq!(portal.state().acknowledged, 1);
    assert_eq!(portal.seen("/acknowledge")[0].method, "POST");
}

#[laravel::test]
#[ignore = "framework bug: after a navigation that commits no page, every click waits 5 seconds; see README"]
async fn a_form_answered_with_205_keeps_what_was_typed(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/").fill("note", "checked the webhooks").await;

    click_then_count(&page, "@dismiss", "#refresh").await;

    // Chrome doesn't reset the form as `205 Reset Content` asks...
    page.assert_path_is("/")
        .assert_value("note", "checked the webhooks")
        .await;
    assert_eq!(portal.statuses("/acknowledge/reset"), [205]);
}

#[laravel::test]
async fn a_fetch_answered_with_204_or_205_is_no_navigation(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/").await;

    click_then_count(&page, "#ping-quietly", "#refresh").await;
    page.assert_see_in("#pings", "1").await;
    click_then_count(&page, "#reset-quietly", "#refresh").await;

    page.assert_see_in("#pings", "2").assert_see_in("#refreshes", "4").await;
    assert_eq!(portal.statuses("/ping"), [204]);
    assert_eq!(portal.statuses("/ping/reset"), [205]);
}

/// The contact page's links open other programs, and its "Copy the address" button is the plain click.
async fn open_another_program(app: Application, link: &str) {
    let page = app.visit("/contact").await;

    click_then_count(&page, link, "#copy").await;

    page.assert_path_is("/contact")
        .assert_see_in("#copied", "Copied support@beacon.test")
        .assert_tab_count(1)
        .await;
}

cases!(open_another_program {
    #[ignore = "framework bug: after a navigation that commits no page, every click waits 5 seconds; see README"]
    a_mailto_link_leaves_the_page_as_it_is: ("@email"),
    #[ignore = "framework bug: after a navigation that commits no page, every click waits 5 seconds; see README"]
    a_tel_link_leaves_the_page_as_it_is: ("@phone"),
    #[ignore = "framework bug: after a navigation that commits no page, every click waits 5 seconds; see README"]
    a_link_with_an_unknown_scheme_leaves_the_page_as_it_is: ("@desk"),
});

#[laravel::test]
async fn a_link_to_an_attachment_downloads_without_leaving(app: Application) {
    let portal = portal(&app);

    act_on_the_status_page(&app, "@export").await.assert_path_is("/").await;

    let export = &portal.seen("/status.csv")[0];
    assert_eq!(
        (export.status, export.header("sec-fetch-dest")),
        (200, Some("document"))
    );
}

#[laravel::test]
async fn a_link_with_the_download_attribute_downloads_a_page(app: Application) {
    let portal = portal(&app);

    act_on_the_status_page(&app, "@save-terms")
        .await
        .assert_path_is("/")
        .assert_dont_see("Terms of service")
        .await;

    assert_eq!(portal.statuses("/legal/terms"), [200]);
}

#[laravel::test]
async fn an_inline_csv_downloads_too_because_chrome_cant_show_it(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/explorer").await;

    click_then_count(&page, "Incidents as CSV", "#try").await;

    page.assert_path_is("/explorer").assert_see_in("#answer", "200").await;
    assert_eq!(
        portal.seen("/api/v1/incidents.csv")[0].header("sec-fetch-mode"),
        Some("navigate")
    );
}

#[laravel::test]
async fn a_javascript_link_runs_its_script(app: Application) {
    let page = act_on_the_status_page(&app, "@print").await;

    page.assert_path_is("/")
        .assert_data_attribute(":is(body)", "printed", "yes")
        .await;
}

#[laravel::test]
async fn a_navigation_that_the_page_stops_is_over(app: Application) {
    let portal = portal(&app);

    let page = act_on_the_status_page(&app, "@impatient").await;

    page.assert_path_is("/")
        .assert_data_attribute(":is(body)", "gave-up", "yes")
        .await;
    // The request did leave, and nobody waited for its two seconds...
    assert!(portal.seen("/reports/uptime").len() <= 1);
}

#[laravel::test]
async fn a_link_to_the_pages_own_url_loads_it_again(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/").click("#refresh").assert_see_in("#refreshes", "1").await;

    click_then_count(&page, "@here", "#refresh").await;

    // The new document starts its count again...
    page.assert_see_in("#refreshes", "2").assert_path_is("/").await;
    assert_eq!(portal.statuses("/"), [200, 200]);
    // ...and takes the place of the old one in the history...
    page.assert_script("navigation.entries().length", 1).await;
}

#[laravel::test]
async fn a_link_to_a_fragment_scrolls_without_a_request(app: Application) {
    let portal = portal(&app);

    let page = act_on_the_status_page(&app, "@jump").await;

    // The move is an entry in the history, and the server heard of none of it...
    page.assert_fragment_is("incidents")
        .assert_script("navigation.entries().length", 2)
        .await;
    assert_eq!(portal.statuses("/"), [200]);
    quickly(
        "going back",
        page.back().assert_fragment_is("").assert_see_in("#refreshes", "2"),
    )
    .await;
}

#[laravel::test]
async fn a_form_with_a_blank_target_opens_a_tab_and_leaves_its_page(app: Application) {
    let page = app.visit("/").await;

    quickly("the click", page.click("@printable")).await;

    page.assert_tab_count(2)
        .assert_path_is("/reports/print")
        .assert_title("Printable status report")
        .switch_to_tab(0)
        .assert_path_is("/")
        .await;
    quickly(
        "the next clicks",
        page.click("#refresh")
            .click("#refresh")
            .assert_see_in("#refreshes", "2"),
    )
    .await;
}

#[laravel::test]
async fn a_link_whose_server_hangs_up_shows_the_browsers_error_page(app: Application) {
    let portal = portal(&app);
    // A server of another address, which the test's proxy connects to as it is...
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port is free");
    let port = listener.local_addr().expect("the listener is bound").port();
    let hung_up = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&hung_up);
    std::thread::spawn(move || {
        for connection in listener.incoming() {
            counter.fetch_add(1, Ordering::SeqCst);
            drop(connection);
        }
    });
    portal.state().upstream = Some(format!("http://localhost:{port}/health"));
    let page = app.visit("/").click("#refresh").await;

    quickly("the click", page.click("@upstream")).await;

    assert_eq!(page.url().await, "chrome-error://chromewebdata/");
    assert!(hung_up.load(Ordering::SeqCst) >= 1);
    page.assert_see_nothing_in(":is(body)").await;
    // The status page comes back from the history, and its clicks don't wait...
    quickly(
        "going back",
        page.back().assert_path_is("/").click("#refresh").click("#refresh"),
    )
    .await;
    page.assert_see_in("#refreshes", "2").await;
}
