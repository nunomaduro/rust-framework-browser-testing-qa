//! Encrypted history, which keeps an account's data from whoever presses "Back" after a logout.

use crate::support::*;

#[laravel::test(app = app)]
async fn an_encrypted_page_comes_back_while_signed_in(app: Application) {
    app.visit("/login")
        .press("Continue as Ada")
        .assert_see("Ada's secret sauce")
        .assert_script("history.state.page instanceof ArrayBuffer", true)
        .click("Recipes")
        .assert_see("Lentil soup")
        .assert_script("history.state.page instanceof ArrayBuffer", false)
        .back()
        .assert_path_is("/account")
        .assert_see("Ada's secret sauce")
        .forward()
        .assert_see("Lentil soup")
        .await;
}

#[laravel::test(app = app)]
async fn going_back_after_a_logout_shows_nothing_private(app: Application) {
    app.visit("/login")
        .press("Continue as Ada")
        .assert_see("Ada's secret sauce")
        .press("Log out")
        .assert_path_is("/login")
        .back()
        .assert_dont_see("Ada's secret sauce")
        .assert_path_is("/login")
        .assert_see("Continue as Ada")
        .assert_no_javascript_errors()
        .await;
}
