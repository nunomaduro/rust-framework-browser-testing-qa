//! Warnings before unsaved changes are lost: a `confirm` on links, and the browser's own on the rest.

use crate::support::*;

#[laravel::test]
async fn staying_keeps_the_changes(app: Application) {
    app.swap(Article::new("Before"));

    app.visit("/edit")
        .fill("#editor", "After")
        .click("Read")
        .assert_dialog_opened("Leave without saving?")
        .dismiss_dialog()
        .assert_path_is("/edit")
        .assert_value("#editor", "After")
        .click("Read")
        .accept_dialog()
        .assert_path_is("/")
        .assert_see_in("#article", "Before")
        .await;
}

#[laravel::test]
async fn a_saved_article_leaves_without_a_warning(app: Application) {
    app.swap(Article::new("Before"));

    app.visit("/edit")
        .fill("#editor", "After")
        .press("Save")
        .assert_see_in("#state", "Saved")
        .click("Read")
        .assert_see_in("#article", "After")
        .assert_script("sessionStorage.getItem('warnings')", None::<String>)
        .await;
}

/// The browser's warning can't stop a test, which accepts it and leaves, whatever leaves the page.
#[laravel::test]
async fn the_browsers_own_warning_lets_the_test_leave(app: Application) {
    app.swap(Article::new("Before"));
    let page = app.visit("/").click("Edit").fill("#editor", "One").refresh().assert_value("#editor", "Before").await;

    page.fill("#editor", "Two").navigate("/edit?again").assert_value("#editor", "Before").await;
    page.fill("#editor", "Three").back().assert_value("#editor", "Before").await;
    page.assert_query_string_missing("again").fill("#editor", "Four").back().assert_path_is("/").assert_see_in("#article", "Before").await;
    page.assert_script("sessionStorage.getItem('warnings')", "4").await;
}
