//! A form made of form-associated custom elements.

use crate::support::*;

#[laravel::test]
async fn booking_through_nested_components(app: Application) {
    app.visit("/")
        .fill("Email", "ada@example.com")
        .radio("star", "4")
        .check("lunch")
        .assert_checked("lunch")
        .press("Choose a room")
        .assert_see("Rooms")
        .fill("Find a room", "lib")
        .assert_dont_see("Atrium")
        .press("Library")
        .assert_missing("Rooms")
        .assert_see("Room: Library")
        .press("Book")
        .assert_path_is("/booked")
        .assert_see_in("#summary", "ada@example.com booked Library at level 4 with lunch")
        .await;
}

/// The label finds the input in the component's shadow root. The name finds the component, which has the
/// focus when its input does.
#[laravel::test]
async fn typing_in_a_component(app: Application) {
    app.visit("/")
        .fill("Email", "ada@example.com")
        .assert_value("Email", "ada@example.com")
        .assert_focused("Email")
        .assert_focused("email")
        .append("Email", ".org")
        .assert_value("Email", "ada@example.com.org")
        .assert_script("new FormData(document.forms[0]).get('email')", "ada@example.com.org")
        .clear("Email")
        .assert_script("document.querySelector('ui-field').matches(':invalid')", true)
        .await;
}

#[laravel::test]
async fn a_component_stops_the_form_with_its_own_message(app: Application) {
    app.visit("/")
        .press("Book")
        .assert_see("Email is missing.")
        .assert_path_is("/")
        .fill("Email", "ada@example.com")
        .assert_dont_see("Email is missing.")
        .press("Book")
        .assert_see_in(".error", "level")
        .await;
}

#[laravel::test]
async fn starting_over_resets_every_component(app: Application) {
    app.visit("/")
        .fill("Email", "ada@example.com")
        .check("Lunch")
        .press("Start over")
        .assert_value("Email", "")
        .assert_not_checked("Lunch")
        .await;
}

#[laravel::test]
async fn a_switch_works_with_the_keyboard(app: Application) {
    app.visit("/")
        .keys("lunch", "Space")
        .assert_checked("lunch")
        .keys("lunch", "Space")
        .assert_not_checked("lunch")
        .check("lunch")
        .uncheck("lunch")
        .assert_not_checked("lunch")
        .await;
}

/// The fieldset around them disables the components, which disable what's inside them.
#[laravel::test]
async fn a_fieldset_disables_components(app: Application) {
    app.visit("/")
        .assert_disabled("note")
        .assert_disabled("Note")
        .assert_button_disabled("Add a guest")
        .assert_enabled("email")
        .assert_button_enabled("Book")
        .execute("document.getElementById('extras').disabled = false")
        .assert_enabled("note")
        .assert_button_enabled("Add a guest")
        .fill("Note", "By the window")
        .assert_value("Note", "By the window")
        .await;
}

#[laravel::test]
async fn going_back_restores_the_components(app: Application) {
    app.visit("/")
        .fill("Email", "ada@example.com")
        .navigate("/gallery")
        .back()
        .assert_value("Email", "ada@example.com")
        .await;
}
