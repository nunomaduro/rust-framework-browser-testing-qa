//! What goes wrong between the application and Acme ID: forged and replayed answers, and an
//! Acme ID that is slow, broken, or down.

use std::time::{Duration, Instant};

use crate::support::*;

const ALERT: &str = "[role=alert]";

#[laravel::test]
async fn an_answer_with_another_state_is_refused_before_acme_id_is_asked(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = sign_in_at_acme(app.visit("/").click("@sign-in"), ADA).await;
    let state = state_of(&page.url().await);
    assert_eq!(state.len(), 32);
    page.navigate(format!("/auth/callback?code=stolen&state={}x", &state[1..]))
        .assert_url_is("http://localhost")
        .assert_see_in(ALERT, "That answer doesn't belong to the sign-in this browser started.")
        .await;
    assert!(!outside.world.calls.lock().unwrap().iter().any(|call| call.party == Party::Identity && call.path == "/token"));

    // The sign-in is spent, so Acme ID's real answer comes too late...
    page.back()
        .assert_title("Share your account · Acme ID")
        .press("Allow")
        .assert_url_is("http://localhost")
        .assert_see_in(ALERT, "Your sign-in expired before Acme ID answered. Start again.")
        .refresh()
        .assert_not_present(ALERT)
        .await;
    assert!(!outside.world.calls.lock().unwrap().iter().any(|call| call.party == Party::Identity && call.path == "/token"));
}

#[laravel::test]
async fn a_code_works_once(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app.visit("/").await;
    sign_in_at_acme(page.click("@sign-in"), ADA).press("Allow").assert_path_is("/dashboard")
        .press("Sign out everywhere")
        .assert_path_is("/signed-out")
        .click("@sign-in")
        .assert_title("Sign in · Acme ID")
        .await;
    let (state, spent) = (state_of(&page.url().await), outside.codes()[0].clone());
    page.navigate(format!("/auth/callback?code={spent}&state={state}"))
        .assert_url_is("http://localhost")
        .assert_see_in(ALERT, "Acme ID didn't accept the sign-in code. It may have been used already.")
        .navigate("/dashboard")
        .assert_see_in(ALERT, "Sign in to open your dashboard.")
        .await;

    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/token").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["POST", "POST"]);
    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/userinfo").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["GET"]);
}

#[laravel::test]
async fn a_press_waits_while_acme_id_takes_two_seconds_to_trade_the_code(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");
    *outside.world.faults.lock().unwrap() = Faults { slow_token: Some(Duration::from_secs(2)), ..Faults::default() };

    let page = sign_in_at_acme(app.visit("/").click("@sign-in"), ADA).await;
    let started = Instant::now();
    page.press("Allow").await;

    // The press waited for the page it leads to, so reading at once finds that page...
    assert_eq!(page.url().await, "http://localhost/dashboard");
    assert_eq!(page.text("[data-test=member-name]").await, "Ada Lovelace");
    assert!(started.elapsed() >= Duration::from_secs(2));
}

#[laravel::test]
async fn a_click_waits_while_acme_id_takes_two_seconds_to_show_its_page(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");
    *outside.world.faults.lock().unwrap() = Faults { slow_authorize: Some(Duration::from_secs(2)), ..Faults::default() };

    let page = app.visit("/").await;
    let started = Instant::now();
    page.click("@sign-in").await;

    assert_eq!(page.url().await.split('?').next(), Some(format!("http://127.0.0.1:{}/login", outside.identity).as_str()));
    assert_eq!(page.value("email").await, "");
    assert!(started.elapsed() >= Duration::from_secs(2));
}

#[laravel::test]
async fn acme_id_answering_500_sends_the_member_back_with_the_reason(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");
    *outside.world.faults.lock().unwrap() = Faults { token_status: Some(500), ..Faults::default() };

    let page = sign_in_at_acme(app.visit("/").click("@sign-in"), ADA)
        .press("Allow")
        .assert_url_is("http://localhost")
        .assert_see_in(ALERT, "Acme ID had a problem (500). Try again in a minute.")
        .await;
    assert!(!outside.world.calls.lock().unwrap().iter().any(|call| call.party == Party::Identity && call.path == "/userinfo"));

    // Acme ID still knows Ada, so the next try needs no form...
    *outside.world.faults.lock().unwrap() = Faults::default();
    page.click("@sign-in").assert_path_is("/dashboard").assert_see_in("@member-name", "Ada Lovelace").await;
}

#[laravel::test]
async fn acme_id_down_for_the_application_alone_sends_the_member_back(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");
    let down = closed_port();
    app.swap(Partners { identity_internal: format!("http://127.0.0.1:{}", down.port), ..outside.partners() });

    sign_in_at_acme(app.visit("/").click("@sign-in"), ADA)
        .press("Allow")
        .assert_url_is("http://localhost")
        .assert_see_in(ALERT, "Acme ID can't be reached right now.")
        .await;
}

/// The click itself passes. The page it leaves behind is the browser's own error page, which is
/// empty in a headless browser, and nothing says which address failed or why.
#[laravel::test]
async fn a_click_to_a_server_that_is_down_lands_on_the_browsers_empty_error_page(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");
    let down = closed_port();
    app.swap(Partners { identity: format!("http://127.0.0.1:{}", down.port), ..outside.partners() });

    let page = app.visit("/").await;
    let started = Instant::now();
    page.click("@sign-in")
        .assert_url_is("chrome-error://chromewebdata")
        .assert_scheme_is("chrome-error")
        .assert_title("")
        .assert_see_nothing_in(":is(body)")
        .await;
    assert!(started.elapsed() < Duration::from_secs(4), "the click took {:?}", started.elapsed());

    page.back()
        .assert_url_is("http://localhost")
        .assert_see_link("Sign in with Acme ID")
        .forward()
        .assert_url_is("chrome-error://chromewebdata")
        .await;
}

#[laravel::test]
async fn refreshing_the_browsers_error_page_opens_acme_id_once_it_is_back(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");
    let down = closed_port();
    let port = down.port;
    app.swap(Partners { identity: format!("http://127.0.0.1:{}", down.port), identity_internal: format!("http://127.0.0.1:{}", down.port), ..outside.partners() });

    let page = app.visit("/").click("@sign-in").assert_scheme_is("chrome-error").await;
    down.socket.listen(128).expect("a bound socket can listen");
    serve(down.socket.into(), Party::Identity, &outside.world);

    sign_in_at_acme(page.refresh().assert_port_is(port), ADA)
        .press("Allow")
        .assert_url_is("http://localhost/dashboard")
        .assert_see_in("@member-name", "Ada Lovelace")
        .await;
}

/// The proxy refuses the connection, so the browser's error names the proxy, and not the refusal.
#[laravel::test]
#[should_panic(expected = "the page couldn't open: net::ERR_SOCKS_CONNECTION_FAILED")]
async fn a_visit_to_a_server_that_is_down_fails_with_the_proxys_error(app: Application) {
    let down = closed_port();

    app.visit(format!("http://127.0.0.1:{}", down.port)).await;
}
