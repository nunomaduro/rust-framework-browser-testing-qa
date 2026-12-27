//! What the application sees of the browser's requests through the test's proxy: headers, the
//! client's address, the HTTP version, methods, large bodies, and how many requests run at once.

use crate::support::*;

#[laravel::test]
async fn a_first_visit_arrives_with_chromes_navigation_headers(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/inspect").await;

    page.assert_see_in("[data-header=host]", "localhost")
        .assert_see_in("[data-header=sec-fetch-site]", "none")
        .assert_see_in("[data-header=sec-fetch-mode]", "navigate")
        .assert_see_in("[data-header=sec-fetch-dest]", "document")
        .assert_see_in("[data-header=referer]", "(none)")
        .assert_see_in("[data-header=origin]", "(none)")
        .assert_see_in("#address", "127.0.0.1")
        .assert_see_in("#url", "http://localhost/inspect")
        .assert_dont_see("over TLS")
        .await;

    let seen = &portal.seen("/inspect")[0];
    assert_eq!(
        (seen.version.as_str(), seen.address.as_str()),
        ("HTTP/1.1", "127.0.0.1")
    );
    assert!(
        seen.header("user-agent").is_some_and(|agent| agent.contains("Chrome/")),
        "{:?}",
        seen.header("user-agent")
    );
    assert_eq!(seen.header("accept-language"), Some("en-US"));
    assert_eq!(seen.header("upgrade-insecure-requests"), Some("1"));
}

#[laravel::test]
async fn a_link_sends_a_referer_and_a_form_an_origin(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/inspect").await;

    page.click("Inspect again")
        .assert_see_in("[data-header=referer]", "http://localhost/inspect")
        .assert_see_in("[data-header=sec-fetch-site]", "same-origin")
        .assert_see_in("[data-header=origin]", "(none)")
        .await;

    page.press("Send PUT from a form")
        .assert_see("\"origin\":\"http://localhost\"")
        .await;
    let echo = &portal.seen("/inspect/echo")[0];
    assert_eq!(echo.header("origin"), Some("http://localhost"));
    assert_eq!(echo.header("referer"), Some("http://localhost/inspect"));
    assert_eq!(echo.header("sec-fetch-user"), Some("?1"));
}

#[laravel::test]
async fn a_host_that_isnt_localhost_gets_no_fetch_metadata_over_http(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/inspect").host("portal.beacon.test").await;

    page.assert_see_in("[data-header=host]", "portal.beacon.test")
        .assert_see_in("[data-header=sec-fetch-site]", "(none)")
        .assert_see_in("#url", "http://portal.beacon.test/inspect")
        .await;

    // Without `Sec-Fetch-Site`, only the form's token gets its request past the forgery check...
    page.press("Send DELETE from a form")
        .assert_see("\"method\":\"DELETE\"")
        .assert_see("\"site\":null")
        .await;
    assert_eq!(portal.statuses("/inspect/echo"), [200]);
    page.back().assert_path_is("/inspect").await;
    let without_a_token: u16 = page
        .script("fetch('/inspect/echo', { method: 'DELETE' }).then((response) => response.status)")
        .await;
    assert_eq!(without_a_token, 403);
}

#[laravel::test]
async fn https_reaches_the_application_as_http_1_1_over_tls(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("https://localhost/inspect").await;

    page.assert_scheme_is("https")
        .assert_see("over TLS")
        .assert_see_in("#url", "https://localhost/inspect")
        .assert_script("isSecureContext", true)
        .await;

    let seen = &portal.seen("/inspect")[0];
    assert_eq!(
        (seen.version.as_str(), seen.header("host")),
        ("HTTP/1.1", Some("localhost"))
    );
    // The browser says which protocol it spoke, too...
    assert_eq!(
        page.script::<String>("performance.getEntriesByType('navigation')[0].nextHopProtocol")
            .await,
        "http/1.1"
    );
}

#[laravel::test]
async fn fetch_sends_put_patch_and_delete_as_they_are(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/inspect").await;

    for method in ["PUT", "PATCH", "DELETE"] {
        page.press(&format!("Send {method}"))
            .assert_see_in("#echo", &format!("\"method\":\"{method}\""))
            .assert_see_in(
                "#echo",
                &format!("\"length\":{}", "{\"sent\":\"\"}".len() + method.len()),
            )
            .assert_see_in("#echo", "\"site\":\"same-origin\"")
            .await;
    }

    let seen = portal.seen("/inspect/echo");
    assert_eq!(
        seen.iter().map(|seen| seen.method.as_str()).collect::<Vec<_>>(),
        ["PUT", "PATCH", "DELETE"]
    );
    assert!(
        seen.iter()
            .all(|seen| seen.header("content-type") == Some("application/json")
                && seen.header("sec-fetch-mode") == Some("cors"))
    );
}

#[laravel::test]
async fn a_form_reaches_put_patch_and_delete_by_spoofing(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/inspect").await;

    for method in ["PUT", "PATCH", "DELETE"] {
        page.press(&format!("Send {method} from a form"))
            .assert_path_is("/inspect/echo")
            .assert_see(&format!("\"method\":\"{method}\""))
            .assert_see("\"ends\":\"=from+a+form\"")
            .back()
            .assert_path_is("/inspect")
            .await;
    }

    // The middleware and the handler see the method that the form asked for, not the `POST` that the browser sent...
    assert_eq!(
        portal
            .seen("/inspect/echo")
            .iter()
            .map(|seen| seen.method.as_str())
            .collect::<Vec<_>>(),
        ["PUT", "PATCH", "DELETE"]
    );
}

#[laravel::test]
async fn a_5_mb_body_from_fetch_arrives_whole(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/inspect").await;

    page.press("Upload 5 MB")
        .assert_see_in("#echo", "\"length\":5242880")
        .assert_see_in("#echo", "\"starts\":\"start-xxxxxx\"")
        .assert_see_in("#echo", "\"ends\":\"xxxxxxxx-end\"")
        .await;

    assert_eq!(
        portal.seen("/inspect/echo")[0].header("content-length"),
        Some("5242880")
    );
}

#[laravel::test]
async fn a_5_mb_form_arrives_whole_and_back_returns_from_its_answer(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app
        .visit("/inspect")
        .execute("document.getElementById('rows').value = 'r'.repeat(5 * 1024 * 1024)")
        .await;

    page.press("Import the rows")
        .assert_path_is("/inspect/echo")
        .assert_see("\"ends\":\"rrrrrrrrrrrr\"")
        .await;

    let length: usize = portal.seen("/inspect/echo")[0]
        .header("content-length")
        .and_then(|length| length.parse().ok())
        .expect("a length");
    assert!(length > 5 * 1024 * 1024, "{length} bytes");
    page.assert_see(&format!("\"length\":{length}"))
        .back()
        .assert_path_is("/inspect")
        .assert_see("Request inspector")
        .await;
}

/// When each answer of the burst arrived, in milliseconds after the click, in order.
async fn answered_after(page: &Page) -> Vec<u32> {
    let mut after: Vec<u32> = page
        .script("[...document.querySelectorAll('#burst-log li')].map((item) => Number(item.dataset.after))")
        .await;
    after.sort_unstable();

    after
}

#[laravel::test]
async fn eight_slow_requests_run_six_at_a_time(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/inspect").await;

    page.press("Send 8 slow requests")
        .assert_see_in("#burst-done", "All 8 answered.")
        .assert_count("#burst-log li", 8)
        .await;

    // HTTP/1.1 gives a host six connections, so the seventh request starts when the first one ends...
    assert_eq!(portal.state().most_slow_at_once, 6);
    let after = answered_after(&page).await;
    assert!(after[6] >= after[0] + 550, "{after:?}");
    assert_eq!(portal.statuses("/api/v1/slow"), [200; 8]);
}

#[laravel::test]
async fn four_open_streams_leave_two_connections_for_everything_else(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/inspect").await;
    for open in 1..=4 {
        page.press("Open a stream")
            .assert_see_in("#streams", &open.to_string())
            .await;
    }

    page.press("Send 8 slow requests")
        .assert_see_in("#burst-done", "All 8 answered.")
        .await;

    assert_eq!(portal.state().most_slow_at_once, 2);
    let after = answered_after(&page).await;
    assert!(after[7] >= 4 * 550, "{after:?}");
    // The streams go on, which doesn't keep the network from being idle or the page from leaving...
    let ticks: u32 = page.text("#ticks").await.parse().expect("a number");
    page.wait_for_network_idle()
        .assert_script(
            &format!("Number(document.getElementById('ticks').textContent) > {ticks}"),
            true,
        )
        .await;
    quickly(
        "leaving the page",
        page.click("Inspect again")
            .assert_see_in("#streams", "0")
            .assert_see_in("[data-header=referer]", "/inspect"),
    )
    .await;
}

#[laravel::test]
async fn a_seventh_stream_and_every_request_after_it_wait_for_a_stream_to_close(app: Application) {
    let portal = app.swap(Portal::default());
    let page = app.visit("/inspect").await;
    for open in 1..=6 {
        page.press("Open a stream")
            .assert_see_in("#streams", &open.to_string())
            .await;
    }

    quickly("the clicks", page.press("Open a stream").press("Send PUT")).await;
    let ticks: u32 = page.text("#ticks").await.parse().expect("a number");
    page.assert_script(
        &format!("Number(document.getElementById('ticks').textContent) >= {}", ticks + 12),
        true,
    )
    .await;

    // The six streams ticked twice each since, and the two requests behind them haven't left the browser...
    assert_eq!(
        page.script::<Vec<u8>>("window.streams.map((stream) => stream.readyState)")
            .await,
        [1, 1, 1, 1, 1, 1, 0]
    );
    assert_eq!(
        (portal.seen("/api/v1/ticks").len(), portal.seen("/inspect/echo").len()),
        (6, 0)
    );
    page.assert_see_nothing_in("#echo").await;

    page.execute("window.streams[0].close(); window.streams[1].close()")
        .assert_see_in("#echo", "\"method\":\"PUT\"")
        .assert_script("window.streams[6].readyState", 1)
        .await;
    assert_eq!(
        (portal.seen("/api/v1/ticks").len(), portal.seen("/inspect/echo").len()),
        (7, 1)
    );
}

#[laravel::test]
#[should_panic(expected = "the browser step `navigate(\"/changelog\")` failed: the page didn't load within 15s")]
async fn six_open_streams_leave_no_connection_for_the_next_page(app: Application) {
    let page = app.visit("/inspect").await;
    for open in 1..=6 {
        page.press("Open a stream")
            .assert_see_in("#streams", &open.to_string())
            .await;
    }

    page.navigate("/changelog").await;
}
