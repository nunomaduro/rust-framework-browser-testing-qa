//! The language cookie covers every subdomain, and the theme and storage belong to one host.

use crate::support::*;

#[laravel::test]
async fn the_language_follows_the_user_and_the_theme_doesnt(app: Application) {
    let people = people().await;

    app.visit(ACME)
        .acting_as(&people.ada)
        .press("Dark theme")
        .assert_see_in("#theme", "dark")
        .navigate("/")
        .press("Português")
        .assert_see_in("#language", "Português")
        .navigate(ACME)
        .assert_see_in("#language", "Português")
        .assert_see_in("#theme", "dark")
        .click("Switch to Globex")
        .assert_see_in("#language", "Português")
        .assert_see_in("#theme", "light")
        .await;
}

#[laravel::test]
async fn the_test_sets_a_cookie_for_one_workspace(app: Application) {
    let people = people().await;

    app.visit(ACME)
        .acting_as(&people.ada)
        .cookie("theme", "dark")
        .assert_see_in("#theme", "dark")
        .assert_attribute(":is(body)", "class", "dark")
        .click("Switch to Globex")
        .assert_see_in("#theme", "light")
        .await;
}

#[laravel::test(app = app::testing::create_with_shared_sessions)]
async fn the_test_sets_a_cookie_for_every_workspace_with_a_shared_session(app: Application) {
    people().await;

    app.visit("/")
        .cookie("language", "Português")
        .assert_see_in("#language", "Português")
        .navigate("http://acme.app.localhost/login")
        .assert_see_in("#language", "Português")
        .await;
}

#[laravel::test]
async fn local_storage_belongs_to_one_workspace(app: Application) {
    let people = people().await;

    app.visit(ACME)
        .acting_as(&people.ada)
        .fill("draft", "Only for Acme")
        .click("Switch to Globex")
        .assert_value("draft", "")
        .navigate(ACME)
        .assert_value("draft", "Only for Acme")
        .await;
}
