//! A list of people that opens while someone types `@`.

use crate::support::*;

#[laravel::test]
async fn picking_a_person_with_the_keyboard(app: Application) {
    let article = app.swap(Article::new(""));

    app.visit("/edit")
        .type_in_slowly("#editor", "Ask @a")
        .assert_count("#people li", 2)
        .keys("#editor", ["ArrowDown", "Enter"])
        .assert_missing("#people")
        .assert_see_in(".mention", "Alan Turing")
        .type_in_slowly("#editor", "today")
        .assert_value("#editor", "Ask Alan Turing today")
        .press("Save")
        .assert_see_in("#state", "Saved")
        .await;

    assert_eq!(article.body(), "Ask @[Alan Turing] today");
}

#[laravel::test]
async fn picking_a_person_with_the_mouse(app: Application) {
    let article = app.swap(Article::new(""));

    app.visit("/edit")
        .type_in_slowly("#editor", "@gr")
        .click("Grace Hopper")
        .assert_missing("#people")
        .append("#editor", "wrote it")
        .press("Save")
        .assert_see_in("#state", "Saved")
        .await;

    assert_eq!(article.body(), "@[Grace Hopper] wrote it");
}

/// The mention can't be edited, so one Backspace removes all of it.
#[laravel::test]
async fn a_mention_is_removed_whole(app: Application) {
    app.swap(Article::new("Thanks @[Ada Lovelace]"));

    app.visit("/edit")
        .assert_value("#editor", "Thanks Ada Lovelace")
        .click("#editor")
        .keys("#editor", ["End", "Backspace"])
        .assert_not_present(".mention")
        .assert_value("#editor", "Thanks ")
        .await;
}
