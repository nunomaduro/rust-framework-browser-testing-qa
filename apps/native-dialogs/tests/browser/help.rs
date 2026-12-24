//! The help page: answers that close each other, and content that stays hidden until a link finds it.

use crate::support::*;

#[laravel::test]
async fn opening_an_answer_closes_the_others_of_its_group(app: Application) {
    app.visit("/help")
        .assert_see("Double-click its name, or focus its row and press F2.")
        .assert_dont_see("Press Share on its row")
        .click("How do I share a file?")
        .assert_see("Press Share on its row and add people by their email address.")
        .assert_dont_see("Double-click its name")
        .assert_attribute_missing("details:first-of-type", "open")
        // The last answer has a group of its own.
        .click("How much storage do I get?")
        .assert_see("Every account starts with 15 GB.")
        .assert_see("Press Share on its row")
        .click("How do I share a file?")
        .assert_dont_see("Press Share on its row")
        .assert_see("Every account starts with 15 GB.")
        .assert_count("details[open]", 1)
        .await;
}

#[laravel::test]
async fn a_link_to_a_closed_answer_opens_it(app: Application) {
    app.visit("/help")
        .assert_dont_see("They wait in the trash")
        .assert_missing("#restoring")
        .click("Restoring a file")
        .assert_fragment_is("restoring")
        .assert_see("They wait in the trash, where Restore brings one back.")
        .assert_visible("#restoring")
        .assert_dont_see("Double-click its name")
        .await;

    // A visit that starts at the answer finds it open too.
    app.visit("/help#restoring").assert_see("They wait in the trash").assert_dont_see("Double-click its name").await;
}

#[laravel::test]
async fn content_hidden_until_found_shows_once_a_link_finds_it(app: Application) {
    app.visit("/help")
        .assert_present("#shortcut-section")
        .assert_missing("#shortcut-section")
        .assert_missing("#shortcut-list")
        .assert_dont_see("Press Delete to move the focused row to the trash.")
        .assert_attribute("#shortcut-section", "hidden", "until-found")
        .click("All shortcuts")
        .assert_see("Press Delete to move the focused row to the trash.")
        .assert_visible("#shortcut-list")
        .assert_attribute_missing("#shortcut-section", "hidden")
        .await;
}
