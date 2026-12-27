//! Signing in: the browser leaves for Acme ID, a real server on another origin, and comes back
//! with a code that the application trades for the person, server to server.

use laravel::http::client;
use serde_json::json;

use crate::support::*;

#[laravel::test]
async fn signing_in_leaves_for_acme_id_and_comes_back(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app
        .visit("/")
        .assert_url_is("http://localhost")
        .click("@sign-in")
        .assert_title("Sign in · Acme ID")
        .assert_scheme_is("http")
        .assert_host_is("127.0.0.1")
        .assert_host_is_not("localhost")
        .assert_port_is(outside.identity)
        .assert_port_is_not(80)
        .assert_url_is("http://127.0.0.1:*/login")
        .assert_url_is(&format!("http://127.0.0.1:{}/login", outside.identity))
        .assert_path_is("/login")
        .assert_query_string_present("return")
        .fill("Email", ADA)
        .fill("Password", PASSWORD)
        .press("Continue")
        .assert_path_is("/authorize")
        .assert_query_string_has("client_id", "workbench")
        .assert_query_string_has("redirect_uri", "http://localhost/auth/callback")
        .assert_query_string_has("code_challenge_method", "S256")
        .assert_see_in("#who", "Ada Lovelace")
        .press("Allow")
        .assert_url_is("http://localhost/dashboard")
        .assert_host_is("localhost")
        .assert_port_is(80)
        .assert_query_string_missing("code")
        .assert_see("Welcome, Ada Lovelace.")
        .assert_see_in("@member-name", "Ada Lovelace")
        .assert_see_in("@member-email", ADA)
        .await;

    assert_eq!(page.url().await, "http://localhost/dashboard");
    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/token").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["POST"]);
    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/userinfo").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["GET"]);
}

#[laravel::test]
async fn the_application_trades_the_code_with_the_verifier_of_its_challenge(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = sign_in_at_acme(app.visit("/").click("@sign-in"), ADA).await;
    let consent = page.url().await;
    page.press("Allow").assert_path_is("/dashboard").await;

    let trade = outside.world.calls.lock().unwrap().iter().find(|call| call.party == Party::Identity && call.path == "/token").cloned().unwrap();
    assert_eq!(trade.input("code"), outside.codes()[0]);
    assert_eq!(trade.input("redirect_uri"), "http://localhost/auth/callback");
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(trade.input("code_verifier").as_bytes()));
    assert!(consent.contains(&format!("code_challenge={challenge}")));
    // The application asks for itself, so nothing of the browser comes along...
    assert_eq!(trade.headers.get("cookie"), None);
    assert_eq!(trade.headers.get("origin"), None);

    // The browser carried the challenge, and never the verifier...
    let verifier = trade.input("code_verifier");
    assert_eq!(verifier.len(), 64);
    for path in ["/authorize", "/login", "/consent"] {
        for call in outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == path) {
            assert!(call.headers.get("user-agent").is_some_and(|agent| agent.contains("Chrome")));
            assert!(!call.query.contains(&verifier) && !call.body.contains(&verifier), "{path} carried the verifier");
        }
    }
}

#[laravel::test]
async fn acme_ids_own_form_decides_what_the_application_learns(app: Application) {
    let _outside = outside_at(&app, "127.0.0.1");

    sign_in_at_acme(app.visit("/").click("@sign-in"), GRACE)
        .assert_checked("share_email")
        .assert_selected("organization", "Analytical Engines")
        .uncheck("Share my email address")
        .assert_not_checked("share_email")
        .select("Sign in for", "Navy Computing")
        .assert_selected("#organization", "Navy Computing")
        .press("Allow")
        .assert_see_in("@member-name", "Grace Hopper")
        .assert_see_in("@member-organization", "Navy Computing")
        .assert_see_in("@member-email", "No email shared")
        .assert_dont_see(GRACE)
        .await;
}

#[laravel::test]
async fn a_wrong_password_stays_at_acme_id(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    app.visit("/")
        .click("Sign in with Acme ID")
        .fill("email", ADA)
        .fill("password", "analytical-engine")
        .keys("password", "Enter")
        .assert_see_in("#problem", "That email and password don't match.")
        .assert_url_is(&format!("http://127.0.0.1:{}/login", outside.identity))
        .assert_value("email", ADA)
        .assert_value("password", "")
        .type_in("password", PASSWORD)
        .keys("password", "Enter")
        .assert_title("Share your account · Acme ID")
        .await;

    assert_eq!(outside.world.logins.lock().unwrap().len(), 1);
}

#[laravel::test]
async fn denying_at_acme_id_returns_with_nothing_shared(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    sign_in_at_acme(app.visit("/").click("@sign-in"), ADA)
        .press("Deny")
        .assert_dialog_opened("Keep your Acme ID from Workbench?")
        .dismiss_dialog()
        .assert_title("Share your account · Acme ID")
        .press("Deny")
        .accept_dialog()
        .assert_url_is("http://localhost")
        .assert_query_string_missing("error")
        .assert_see_in("[role=alert]", "You declined to share your Acme ID. Nothing was shared.")
        .assert_see_link("Sign in with Acme ID")
        .await;

    assert!(!outside.world.calls.lock().unwrap().iter().any(|call| call.party == Party::Identity && call.path == "/token"));
}

#[laravel::test]
async fn the_trade_can_be_faked_while_the_browser_uses_the_real_acme_id(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");
    let http = client::fake().with("*/token", json!({ "access_token": "a-faked-token" })).with(
        "*/userinfo",
        json!({ "sub": "u-katherine", "name": "Katherine Johnson", "organization": "Flight Research" }),
    );

    sign_in_at_acme(app.visit("/").click("@sign-in"), ADA)
        .press("Allow")
        .assert_see_in("@member-name", "Katherine Johnson")
        .assert_see_in("@member-organization", "Flight Research")
        .await;

    let code = outside.codes()[0].clone();
    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request.url() == format!("http://127.0.0.1:{}/token", outside.identity) && request.data()["code"] == code.as_str()
    });
    http.assert_sent(|request| {
        request.url().ends_with("/userinfo") && request.has_header("authorization", "Bearer a-faked-token")
    });
    assert!(!outside.world.calls.lock().unwrap().iter().any(|call| call.party == Party::Identity && call.path == "/token"));
}

/// Acme ID has a `/login` of its own, and the assertions on the path don't tell the two apart.
#[laravel::test]
async fn assert_route_passes_on_acme_ids_page_with_the_same_path(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    app.visit("/")
        .click("@sign-in")
        .assert_title("Sign in · Acme ID")
        .assert_port_is(outside.identity)
        .assert_route(app::auth::login, ())
        .assert_path_is("/login")
        .assert_url_is("/login")
        .await;
}

#[laravel::test]
async fn the_window_keeps_its_size_at_acme_id_and_back(app: Application) {
    let _outside = outside_at(&app, "127.0.0.1");

    let page =
        app.visit("/").resize(500, 600).click("@sign-in").assert_script("[innerWidth, innerHeight]", [500, 600]).await;
    sign_in_at_acme(&page, ADA)
        .press("Allow")
        .assert_path_is("/dashboard")
        .assert_script("[innerWidth, innerHeight]", [500, 600])
        .assert_see("Help is ready with 3 topics.")
        .await;
}

/// The browser asks the test's proxy for these names, which connects them to `localhost`.
async fn acme_id_by_name(app: Application, host: &str, pattern: &str) {
    let outside = outside_at(&app, host);

    sign_in_at_acme(app.visit("/").click("@sign-in"), ADA)
        .assert_host_is(host)
        .assert_host_is(pattern)
        .assert_port_is(outside.identity)
        .assert_url_is(&format!("http://{host}:{}/authorize", outside.identity))
        .press("Allow")
        .assert_url_is("http://localhost/dashboard")
        .assert_see_in("@member-name", "Ada Lovelace")
        .assert_see("Help is ready with 3 topics.")
        .assert_no_smoke()
        .await;
}

cases!(acme_id_by_name {
    acme_id_on_another_port_of_localhost: ("localhost", "local*"),
    acme_id_on_a_name_under_localhost: ("id.localhost", "*.localhost"),
});

/// Cookies belong to a host whatever its port, so a server on `localhost` gets the application's.
async fn cookies_at_acme_id(app: Application, host: &str, gets_them: bool) {
    let outside = outside_at(&app, host);

    app.visit("/").click("@sign-in").assert_title("Sign in · Acme ID").await;

    let request = outside.world.calls.lock().unwrap().iter().find(|call| call.party == Party::Identity && call.path == "/authorize").cloned().unwrap();
    assert_eq!(request.cookie("laravel_session").is_some(), gets_them);
    assert_eq!(request.cookie("XSRF-TOKEN").is_some(), gets_them);
}

cases!(cookies_at_acme_id {
    a_server_on_another_port_of_localhost_gets_the_applications_cookies: ("localhost", true),
    a_server_on_an_ip_address_gets_no_cookies: ("127.0.0.1", false),
});

#[laravel::test(app = app::testing::create_secure)]
async fn an_https_application_signs_in_at_acme_id_over_http(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    sign_in_at_acme(app.visit("/").assert_scheme_is("https").assert_port_is(443).click("@sign-in"), ADA).press("Allow").assert_path_is("/dashboard")
        .assert_url_is("https://workbench.test/dashboard")
        .assert_see_in("@member-name", "Ada Lovelace")
        .assert_see("Help is ready with 3 topics.")
        .assert_no_smoke()
        .back()
        .assert_scheme_is("http")
        .assert_port_is(outside.identity)
        .assert_url_is("http://127.0.0.1:*/authorize")
        .forward()
        .assert_scheme_is("https")
        .assert_url_is("https://*.test/dashboard")
        .await;

    assert_eq!(
        outside.world.calls.lock().unwrap().iter().find(|call| call.party == Party::Identity && call.path == "/token").unwrap().input("redirect_uri"),
        "https://workbench.test/auth/callback"
    );
}
