//! Slots, and what they leave out.

use crate::support::*;

#[laravel::test]
async fn tabs_show_one_panel(app: Application) {
    app.visit("/gallery")
        .assert_see("Fields take text.")
        .assert_dont_see("Buttons take clicks.")
        .press("Buttons")
        .assert_see("Buttons take clicks.")
        .assert_dont_see("Fields take text.")
        .assert_button_disabled("Unavailable")
        .await;
}

/// A shadow root shows only the content that one of its slots takes.
#[laravel::test]
async fn content_without_a_slot_isnt_seen(app: Application) {
    app.visit("/gallery")
        .assert_see_in("#empty", "Nothing to show.")
        .assert_dont_see("Bold text that no slot takes.")
        .assert_dont_see("Text that no slot takes.")
        .await;
}

#[laravel::test]
async fn a_filled_slot_hides_its_default(app: Application) {
    app.visit("/gallery")
        .assert_see_in("#full", "All is well.")
        .assert_dont_see("Text that no slot takes.")
        .execute("document.getElementById('empty').remove()")
        .assert_dont_see("Nothing to show.")
        .await;
}

#[laravel::test]
#[should_panic(expected = "enabled")]
async fn a_disabled_component_cant_be_pressed(app: Application) {
    app.visit("/gallery").press("Buttons").press("Unavailable").await;
}

/// The click waits for the script that enables the button the server rendered.
#[laravel::test]
async fn a_component_that_the_server_rendered_waits_for_its_script(app: Application) {
    app.visit("/declarative").press("Add one").press("Add one").assert_see_in("ui-counter > output, output", "2").await;
}
