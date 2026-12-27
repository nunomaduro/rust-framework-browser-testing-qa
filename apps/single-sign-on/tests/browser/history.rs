//! Going back and forward between the application's pages and Acme ID's, and refreshing the
//! pages of another origin.

use std::time::{Duration, Instant};

use crate::support::*;

#[laravel::test]
async fn back_and_forward_cross_between_the_application_and_acme_id(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app.visit("/").await;
    sign_in_at_acme(page.click("@sign-in"), ADA).press("Allow").assert_path_is("/dashboard")
        .back()
        .assert_title("Share your account · Acme ID")
        .assert_port_is(outside.identity)
        .back()
        .assert_title("Sign in · Acme ID")
        .assert_path_is("/login")
        .back()
        .assert_url_is("http://localhost")
        .assert_see_link("Sign in with Acme ID")
        .forward()
        .assert_url_is(&format!("http://127.0.0.1:{}/login", outside.identity))
        .forward()
        .assert_url_is(&format!("http://127.0.0.1:{}/authorize", outside.identity))
        .forward()
        .assert_url_is("http://localhost/dashboard")
        .assert_see_in("@member-name", "Ada Lovelace")
        .back()
        .back()
        .back()
        .assert_url_is("http://localhost")
        // The page that the browser kept still works...
        .click("Team")
        .assert_path_is("/team")
        .back()
        .assert_path_is("/")
        .await;

    // Going through its history asked Acme ID for nothing new...
    assert_eq!(outside.codes().len(), 1);
}

#[laravel::test]
async fn back_on_the_first_page_stays_there_with_acme_id_ahead(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app
        .visit("/")
        .click("@sign-in")
        .assert_title("Sign in · Acme ID")
        .back()
        .assert_url_is("http://localhost")
        .await;
    let started = Instant::now();
    page.back().back().await;
    assert_eq!(page.url().await, "http://localhost/");
    assert!(started.elapsed() < Duration::from_secs(4), "going back took {:?}", started.elapsed());

    page.forward()
        .assert_url_is(&format!("http://127.0.0.1:{}/login", outside.identity))
        .fill("Email", GRACE)
        .assert_value("email", GRACE)
        .await;
}

#[laravel::test]
async fn forward_on_the_newest_page_returns_at_once_within_the_application(app: Application) {
    let page = app.visit("/").click("Team").assert_path_is("/team").await;

    let started = Instant::now();
    page.forward().await;

    assert_eq!(page.url().await, "http://localhost/team");
    assert!(started.elapsed() < Duration::from_secs(4), "going forward took {:?}", started.elapsed());
}

#[laravel::test]
async fn forward_on_the_newest_page_returns_at_once_after_acme_id(app: Application) {
    let _outside = outside_at(&app, "127.0.0.1");
    let page = app.visit("/").click("@sign-in").assert_title("Sign in · Acme ID").await;

    let started = Instant::now();
    page.forward().await;

    assert!(started.elapsed() < Duration::from_secs(4), "going forward took {:?}", started.elapsed());
}

#[laravel::test]
async fn refreshing_acme_ids_page_asks_acme_id_again(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app.visit("/").await;
    sign_in_at_acme(page.click("@sign-in"), ADA).press("Allow").assert_path_is("/dashboard")
        .navigate(format!("http://127.0.0.1:{}/", outside.identity))
        .assert_see_in("#who", "Signed in as Ada Lovelace")
        .assert_see_in("#views", "Opened 1 times.")
        .refresh()
        .assert_see_in("#views", "Opened 2 times.")
        .refresh()
        .assert_see_in("#views", "Opened 3 times.")
        .assert_url_is(&format!("http://127.0.0.1:{}", outside.identity))
        .await;

    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/").count(), 3);
}

/// A person's browser asks before it posts a form again. The test's browser doesn't.
#[laravel::test]
async fn refreshing_the_answer_to_a_posted_form_posts_it_again_without_asking(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app
        .visit("/")
        .click("@sign-in")
        .fill("Email", ADA)
        .fill("Password", "analytical-engine")
        .press("Continue")
        .assert_see_in("#problem", "That email and password don't match.")
        .await;
    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/login").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["GET", "POST"]);

    page.refresh().assert_see_in("#problem", "That email and password don't match.").assert_value("email", ADA).await;
    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/login").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["GET", "POST", "POST"]);
}

#[laravel::test]
async fn a_visit_opens_acme_id_and_a_path_leads_back_to_the_application(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    app.visit(format!("http://127.0.0.1:{}/", outside.identity))
        .assert_title("Acme ID")
        .assert_see_in("#who", "You aren't signed in.")
        .click("Sign in")
        .fill("Email", GRACE)
        .fill("Password", PASSWORD)
        .press("Continue")
        .assert_see_in("#who", "Signed in as Grace Hopper (grace@acme.test).")
        // A path is one of the application's, whatever page is open...
        .navigate("/team")
        .assert_url_is("http://localhost/team")
        .back()
        .assert_title("Your account · Acme ID")
        .navigate("/login")
        .assert_title("Share your account · Acme ID")
        .assert_see_in("#who", "Grace Hopper")
        .await;
}

/// Without a scheme, only the application's own addresses are addresses. This one is a path.
#[laravel::test]
async fn an_ip_address_without_a_scheme_is_a_path_of_the_application(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    app.visit(format!("127.0.0.1:{}/login", outside.identity))
        .assert_url_is(&format!("http://localhost/127.0.0.1:{}/login", outside.identity))
        .assert_see("404")
        .await;

    assert!(!outside.world.calls.lock().unwrap().iter().any(|call| call.party == Party::Identity && call.path == "/login"));
}

/// And this one reads as a URL whose scheme is `localhost`, which the browser gives up on.
#[laravel::test]
#[should_panic(expected = "the page couldn't open: net::ERR_ABORTED")]
async fn another_port_of_localhost_without_a_scheme_fails_to_open(app: Application) {
    let outside = outside_at(&app, "localhost");

    app.visit(format!("localhost:{}/login", outside.identity)).await;
}
