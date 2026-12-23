//! The time between the server's page and the script that makes it work.

use crate::support::*;

/// The button is there, visible, and does nothing for almost a second. The click waits for it to work.
#[laravel::test(app = app)]
async fn a_click_waits_for_the_page_to_hydrate(app: Application) {
    app.visit("/?slow").press("Like").assert_see("1 likes").press("Like").assert_see("2 likes").await;
}

#[laravel::test(app = app)]
async fn typing_waits_for_the_page_to_hydrate(app: Application) {
    app.visit("/?slow")
        .fill("filter", "soup")
        .assert_count("#recipes li", 2)
        .assert_dont_see("Apple pie")
        .assert_value("filter", "soup")
        .await;
}

/// The link works before the script does, as a full page load, so only the script's own visit keeps the window.
#[laravel::test(app = app)]
async fn a_link_waits_for_the_page_to_hydrate(app: Application) {
    app.visit("/?slow")
        .execute("window.isSame = true")
        .click("Clock")
        .assert_see("Rendered in the browser")
        .assert_script("window.isSame === true", true)
        .await;
}

#[laravel::test(app = app)]
async fn each_reload_hydrates_again(app: Application) {
    app.visit("/?slow")
        .press("Like")
        .assert_see("1 likes")
        .refresh()
        .assert_see("0 likes")
        .press("Like")
        .assert_see("1 likes")
        .await;
}

/// React throws the server's text away and renders the page again, and the page still works.
#[laravel::test(app = app)]
async fn a_mismatch_is_repaired_in_the_browser(app: Application) {
    app.visit("/clock")
        .assert_script("window.served.includes('Rendered on the server')", true)
        .assert_see("Rendered in the browser")
        .press("Wind")
        .assert_see("1 turns")
        .await;
}

/// The page looks right, so only the error tells that it rendered twice.
#[laravel::test(app = app)]
#[should_panic(expected = "Minified React error #418")]
async fn a_mismatch_is_a_javascript_error(app: Application) {
    app.visit("/clock").assert_see("Rendered in the browser").assert_no_javascript_errors().await;
}
