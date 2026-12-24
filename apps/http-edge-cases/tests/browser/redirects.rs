//! Short links: redirects of each status after a GET and after a POST, chains, a loop, targets with
//! a fragment, a query, or another host, and pages that move on by a header, a `<meta>` tag, or a
//! script. Each test also asks `back()` which of them left a history entry.

use crate::support::*;

const STATUSES: [u16; 5] = [301, 302, 303, 307, 308];

#[laravel::test]
async fn a_get_follows_every_redirect_status_as_a_get(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/links").await;

    for status in STATUSES {
        page.click(&format!("Launch post {status}"))
            .assert_path_is("/landing")
            .assert_query_string_has("via", &status.to_string())
            .assert_see_in("#method", "GET")
            // The redirect is no entry of its own, so one step back reaches the links...
            .back()
            .assert_path_is("/links")
            .await;
    }

    // The browser keeps a permanent redirect, and follows it the next time without asking...
    for status in STATUSES {
        page.click(&format!("Launch post {status}"))
            .assert_path_is("/landing")
            .assert_see_in("#method", "GET")
            .back()
            .await;
        let asked = if matches!(status, 301 | 308) { 1 } else { 2 };
        assert_eq!(
            portal.statuses(&format!("/go/{status}")).len(),
            asked,
            "after a {status}"
        );
    }
    assert_eq!(portal.seen("/landing").len(), 10);
}

#[laravel::test]
async fn a_post_keeps_its_method_and_body_only_through_307_and_308(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/links").await;

    for status in STATUSES {
        let (method, note) = match status {
            307 | 308 => ("POST", format!("sent with {status}")),
            _ => ("GET", "none".to_owned()),
        };

        page.press(&format!("Share with {status}"))
            .assert_path_is("/landing")
            .assert_query_string_has("via", &status.to_string())
            .assert_see_in("#method", method)
            .assert_see_in("#note", &note)
            .back()
            .assert_path_is("/links")
            .await;

        let landed = portal.seen("/landing").pop().expect("the landing page was asked for");
        assert_eq!(landed.method, method);
        assert_eq!(
            landed.header("content-type").is_some(),
            method == "POST",
            "after a {status}"
        );
        assert_eq!(portal.seen(&format!("/go/{status}"))[0].method, "POST");
    }
}

#[laravel::test]
async fn a_chain_of_ten_redirects_is_one_step(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/links").await;

    quickly(
        "the chain",
        page.click("Ten hops")
            .assert_path_is("/landing")
            .assert_query_string_has("via", "chain"),
    )
    .await;

    let hops = portal
        .state()
        .seen
        .iter()
        .filter(|seen| seen.path.starts_with("/hop/"))
        .count();
    assert_eq!(hops, 11);
    page.assert_script("navigation.entries().length", 2)
        .back()
        .assert_path_is("/links")
        .await;
}

#[laravel::test]
async fn a_redirect_loop_ends_on_the_browsers_error_page(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/links").await;

    quickly("the loop", page.click("A link to itself")).await;

    // Chrome gives up after 20 redirects, and its error page has another address and no text...
    assert_eq!(portal.statuses("/loop").len(), 20);
    assert_eq!(page.url().await, "chrome-error://chromewebdata/");
    page.assert_scheme_is("chrome-error")
        .assert_path_is("/")
        .assert_title("")
        .assert_dont_see("Short links")
        .await;
    quickly(
        "going back",
        page.back()
            .assert_path_is("/links")
            .click("#count")
            .assert_see_in("#clicks", "1"),
    )
    .await;
}

#[laravel::test]
#[should_panic(
    expected = "the browser step `visit(\"/loop\")` failed: the page couldn't open: net::ERR_TOO_MANY_REDIRECTS"
)]
async fn a_visit_to_a_redirect_loop_fails_with_chromes_reason(app: Application) {
    app.visit("/loop").await;
}

#[laravel::test]
async fn a_redirect_keeps_or_adds_a_fragment_and_a_query(app: Application) {
    let page = app.visit("/links").await;

    // The server names the fragment...
    page.click("Pricing section")
        .assert_path_is("/landing")
        .assert_fragment_is("pricing")
        .assert_script("window.scrollY > 500", true)
        .back()
        .await;
    // ...or the link does, and the browser carries it over the redirect...
    page.click("Launch post at the questions")
        .assert_path_is("/landing")
        .assert_query_string_has("via", "302")
        .assert_fragment_is("faq")
        .back()
        .await;
    page.click("Spring campaign")
        .assert_query_string_has("campaign", "spring launch")
        .assert_query_string_has("via", "query")
        .assert_see_in("#query", "via=query&campaign=spring+launch")
        .await;
}

#[laravel::test]
async fn a_redirect_to_another_host_of_the_application_arrives_there(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/links").await;

    page.click("Documentation")
        .assert_host_is("docs.localhost")
        .assert_path_is("/landing")
        .assert_see_in("#host", "docs.localhost")
        .await;

    assert_eq!(portal.seen("/landing")[0].header("host"), Some("docs.localhost"));
    // The other host is another origin, with a history that the page can't see into...
    page.back()
        .assert_host_is("localhost")
        .assert_path_is("/links")
        .forward()
        .assert_host_is("docs.localhost")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: after a navigation that commits no page, every click waits 5 seconds; see README"]
async fn a_redirect_to_a_mailto_address_leaves_the_page_as_it_is(app: Application) {
    let portal = portal(&app);
    let page = app.visit("/links").await;

    quickly("the click", page.click("Write to support")).await;
    quickly(
        "the next clicks",
        page.click("#count").click("#count").assert_see_in("#clicks", "2"),
    )
    .await;

    page.assert_path_is("/links").await;
    assert_eq!(portal.statuses("/to/mail"), [302]);
}

/// A page that sends the browser on by itself needs no step, and leaves no entry behind.
async fn moves_on_without_an_entry(app: Application, link: &str, via: &str) {
    let page = app.visit("/links").await;

    page.click(link)
        .assert_path_is("/landing")
        .assert_query_string_has("via", via)
        .await;

    page.assert_script("navigation.entries().length", 2)
        .back()
        .assert_path_is("/links")
        .await;
}

cases!(moves_on_without_an_entry {
    a_refresh_header_moves_on: ("Old launch post", "refresh-header"),
    a_meta_refresh_moves_on_at_once: ("Old pricing", "meta-0"),
    a_meta_refresh_moves_on_after_a_second: ("Older pricing", "meta-1"),
});

/// Open a page whose script moves on, and go back. `entry` says whether the page stays in the
/// history: then `back()` opens it again, and its script moves on once more.
async fn moves_on_by_script(app: Application, how: &str, after: &str, entry: bool) {
    let portal = portal(&app);
    let page = app.visit("/links").await;

    page.navigate(format!("/moved/script?how={how}&after={after}"))
        .assert_path_is("/landing")
        .assert_query_string_has("via", &format!("{how}-{after}"))
        .await;
    page.assert_script("navigation.entries().length", if entry { 3 } else { 2 })
        .await;

    if entry {
        page.back()
            .assert_path_is("/landing")
            .assert_see("Beacon 2.0 is here")
            .await;
        assert_eq!(portal.seen("/landing").len(), 2);
    } else {
        page.back().assert_path_is("/links").await;
        assert_eq!(portal.seen("/landing").len(), 1);
    }
}

cases!(moves_on_by_script {
    location_replace_at_once_leaves_no_entry: ("replace", "0", false),
    location_replace_after_half_a_second_leaves_no_entry: ("replace", "500", false),
    location_replace_after_a_fetch_leaves_no_entry: ("replace", "fetch", false),
    // Before the page has loaded, Chrome treats `assign` as `replace`...
    location_assign_at_once_leaves_no_entry: ("assign", "0", false),
    location_assign_after_50_ms_is_an_entry_that_back_bounces_off: ("assign", "50", true),
    location_assign_after_half_a_second_is_an_entry_that_back_bounces_off: ("assign", "500", true),
    location_assign_after_a_fetch_is_an_entry_that_back_bounces_off: ("assign", "fetch", true),
});
