//! Signing in with a popup: Acme ID's page, in a window of its own, sends the code to the page
//! that opened it and closes itself.

use crate::support::*;

#[laravel::test]
async fn the_popup_signs_in_and_closes_itself(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app.visit("/").await;
    page.press("Sign in with a popup")
        .assert_tab_count(2)
        // The steps go on in the popup, which the application redirected to Acme ID...
        .assert_url_is(&format!("http://127.0.0.1:{}/login", outside.identity))
        .switch_to_tab(0)
        .assert_url_is("http://localhost")
        .assert_see_in("#popup-state", "Waiting for the Acme ID window…")
        .switch_to_tab(1)
        .await;
    sign_in_at_acme(&page, ADA)
        .assert_script("window.opener !== null", true)
        .press("Allow")
        // The popup is gone, so the steps go on in the page that opened it...
        .assert_tab_count(1)
        .assert_url_is("http://localhost/dashboard")
        .assert_see("Welcome, Ada Lovelace.")
        .assert_see_in("@member-name", "Ada Lovelace")
        .await;

    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/token").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["POST"]);
    assert_eq!(outside.world.calls.lock().unwrap().iter().find(|call| call.party == Party::Identity && call.path == "/token").unwrap().input("redirect_uri"), "http://localhost/auth/popup");
}

#[laravel::test]
async fn a_popup_that_closes_at_once_leaves_the_steps_in_the_page_that_opened_it(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app.visit("/").await;
    sign_in_at_acme(page.click("@sign-in"), ADA).press("Allow").assert_path_is("/dashboard")
        .press("Sign out")
        .assert_url_is("http://localhost")
        // Acme ID knows Ada, so its window opens, answers, and closes without a step in it...
        .press("Sign in with a popup")
        .assert_url_is("http://localhost/dashboard")
        .assert_tab_count(1)
        .assert_see_in("@member-name", "Ada Lovelace")
        .await;

    assert_eq!(outside.codes().len(), 2);
    assert_eq!(outside.world.calls.lock().unwrap().iter().filter(|call| call.party == Party::Identity && call.path == "/consent").map(|call| call.method.as_str()).collect::<Vec<_>>(), ["POST"]);
}

#[laravel::test]
async fn denying_in_the_popup_tells_the_page_that_opened_it(app: Application) {
    let outside = outside_at(&app, "127.0.0.1");

    let page = app.visit("/").await;
    sign_in_at_acme(page.press("Sign in with a popup"), GRACE)
        .press("Deny")
        .assert_dialog_opened("Keep your Acme ID from Workbench?")
        .dismiss_dialog()
        .assert_tab_count(2)
        .assert_title("Share your account · Acme ID")
        .press("Deny")
        .accept_dialog()
        .assert_tab_count(1)
        .assert_url_is("http://localhost")
        .assert_see_in("#popup-state", "You declined to share your Acme ID. Nothing was shared.")
        .assert_button_enabled("Sign in with a popup")
        .await;

    assert!(!outside.world.calls.lock().unwrap().iter().any(|call| call.party == Party::Identity && call.path == "/token"));
}
