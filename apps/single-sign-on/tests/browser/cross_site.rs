//! What the browser sends when another site leads back to the application: Acme ID's posted
//! answer, its own session next to the application's, and signing out of both.

use std::time::Duration;

use crate::support::*;

const ALERT: &str = "[role=alert]";

/// Acme ID answers with a page that posts a form to the application. The session cookie is
/// `SameSite=Lax`, so the browser sends it with that post only when Acme ID is on the same site.
async fn posted_answer(app: Application, host: &str, link: &str, path: &str, shown: &str) {
    let outside = outside_at(&app, host);

    let page = app.visit("/").await;
    sign_in_at_acme(page.click("Other ways to sign in").click(link), ADA)
        .assert_query_string_has("response_mode", "form_post")
        .press("Allow")
        .assert_host_is("localhost")
        .assert_path_is(path)
        .assert_see(shown)
        .await;

    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/consent").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["POST"]);
}

const EXPIRED: &str = "Your sign-in expired before Acme ID answered. Start again.";
const WELCOME: &str = "Welcome, Ada Lovelace.";
const FORGERY: &str = "CSRF token mismatch.";

cases!(posted_answer {
    a_post_from_another_site_arrives_without_the_session: ("127.0.0.1", "@sign-in-form", "/", EXPIRED),
    a_post_from_another_site_fails_the_forgery_check: (
        "127.0.0.1",
        "@sign-in-protected",
        "/auth/protected-callback",
        FORGERY
    ),
    a_post_from_another_site_that_is_relayed_as_a_get_finds_the_session: (
        "127.0.0.1",
        "@sign-in-relay",
        "/dashboard",
        WELCOME
    ),
    a_post_from_another_port_of_localhost_brings_the_session: ("localhost", "@sign-in-form", "/dashboard", WELCOME),
    a_post_from_another_port_of_localhost_still_fails_the_forgery_check: (
        "localhost",
        "@sign-in-protected",
        "/auth/protected-callback",
        FORGERY
    ),
    a_post_from_a_name_under_localhost_arrives_without_the_session: ("id.localhost", "@sign-in-form", "/", EXPIRED),
});

/// Acme ID's page posts its form when it has loaded, which is a second navigation after the press.
#[laravel::test]
async fn a_press_waits_through_the_page_that_posts_the_answer(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");
    *outside.world.faults.lock().unwrap() = Faults { slow_token: Some(Duration::from_secs(1)), ..Faults::default() };

    let page = app.visit("/").await;
    sign_in_at_acme(page.click("Other ways to sign in").click("@sign-in-relay"), ADA).press("Allow").await;

    assert_eq!(page.url().await, "http://localhost/dashboard");
    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/token").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["POST"]);
}

/// The application starts a session for the post that came without one, and that session's cookie
/// replaces the member's.
#[laravel::test]
async fn a_post_from_another_site_signs_the_member_out(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app.visit("/").await;
    sign_in_at_acme(page.click("@sign-in"), ADA).press("Allow").assert_path_is("/dashboard")
        .navigate("/login?via=form")
        // Acme ID knows Ada and what she allowed, so its page posts the answer at once...
        .assert_url_is("http://localhost")
        .assert_see_in(ALERT, EXPIRED)
        .navigate("/dashboard")
        .assert_path_is("/")
        .assert_see_in(ALERT, "Sign in to open your dashboard.")
        .await;

    assert_eq!(outside.codes().len(), 2);
    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/token").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["POST"]);
}

#[laravel::test]
async fn two_visits_are_two_people_at_acme_id(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");
    let ada = app.visit("/").await;
    let grace = app.visit("/").await;

    sign_in_at_acme(ada.click("@sign-in"), ADA).press("Allow").assert_path_is("/dashboard").await;
    // Acme ID has never seen the second browser, so it asks who this is...
    sign_in_at_acme(grace.click("@sign-in"), GRACE).press("Allow").assert_path_is("/dashboard").assert_see_in("@member-name", "Grace Hopper").await;

    ada.refresh()
        .assert_see_in("@member-name", "Ada Lovelace")
        .navigate(format!("http://127.0.0.1:{}/", outside.identity))
        .assert_see_in("#who", "Signed in as Ada Lovelace")
        .await;
    grace.navigate(format!("http://127.0.0.1:{}/", outside.identity)).assert_see_in("#who", "Signed in as Grace Hopper").await;
    assert_eq!(outside.world.logins.lock().unwrap().len(), 2);
}

#[laravel::test]
async fn acme_id_remembers_the_person_and_what_they_allowed(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app.visit("/").await;
    sign_in_at_acme(page.click("@sign-in"), ADA).press("Allow").assert_path_is("/dashboard")
        .press("Sign out")
        .assert_url_is("http://localhost")
        .assert_see("You're signed out of Workbench.")
        .click("@sign-in")
        // No form and no question this time: Acme ID redirects straight back...
        .assert_url_is("http://localhost/dashboard")
        .assert_see_in("@member-name", "Ada Lovelace")
        .back()
        .assert_url_is("http://localhost")
        .await;

    assert_eq!(outside.world.logins.lock().unwrap().len(), 1);
    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/login").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["GET", "POST"]);
    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/consent").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["POST"]);
    assert_eq!(outside.codes().len(), 2);
}

#[laravel::test]
async fn signing_out_everywhere_goes_through_acme_id_and_back(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app.visit("/").await;
    sign_in_at_acme(page.click("@sign-in"), ADA).press("Allow").assert_path_is("/dashboard")
        .press("Sign out everywhere")
        .assert_url_is("http://localhost/signed-out")
        .assert_see_in("#signed-out", "Your session at Workbench and at Acme ID has ended.")
        .await;

    // The redirect is a `GET` that the member started, so Acme ID's own cookie came with it...
    let left = outside.world.calls.lock().unwrap().iter().find(|call| call.party == Party::Identity && call.path == "/logout").cloned().unwrap();
    assert!(left.cookie("acme_id").is_some());
    assert_eq!(left.input("post_logout_redirect_uri"), "http://localhost/signed-out");
    assert_eq!(outside.world.logins.lock().unwrap().len(), 0);

    page.navigate("/dashboard")
        .assert_see_in(ALERT, "Sign in to open your dashboard.")
        .click("@sign-in")
        .assert_title("Sign in · Acme ID")
        .navigate(format!("http://127.0.0.1:{}/", outside.identity))
        .assert_see_in("#who", "You aren't signed in.")
        .await;
}
