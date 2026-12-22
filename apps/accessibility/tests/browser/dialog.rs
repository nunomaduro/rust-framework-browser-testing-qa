//! A modal dialog that keeps the focus inside, hides the rest from assistive technology with
//! `inert`, and gives the focus back to its opener. Also a native `<dialog>`.

use crate::support::*;

#[laravel::test]
async fn opening_focuses_the_first_field(app: Application) {
    app.visit("/dialog")
        .click("#open")
        .assert_visible("#dialog")
        .assert_focused("#dialog-name")
        .assert_aria_attribute("#dialog", "modal", "true")
        .assert_aria_attribute("#dialog", "labelledby", "dialog-title")
        .assert_see_in("#dialog-title", "Edit your name")
        .await;
}

#[laravel::test]
async fn the_rest_of_the_page_turns_inert(app: Application) {
    app.visit("/dialog")
        .click("#open")
        .assert_attribute(":is(header)", "inert", "")
        .assert_attribute(":is(footer)", "inert", "")
        .assert_attribute("#after", "inert", "")
        .assert_attribute_missing("#dialog", "inert")
        .await;
}

async fn tabs_to(app: Application, keys: &[&str], focused: &str) {
    app.visit("/dialog")
        .click("#open")
        .keys(":focus", keys.to_vec())
        .assert_focused(focused)
        .await;
}

cases!(tabs_to {
    tab_moves_to_the_link: (&["Tab"], "#dialog-link"),
    tab_skips_the_disabled_button: (&["Tab", "Tab"], "#dialog-cancel"),
    tab_reaches_the_last_button: (&["Tab", "Tab", "Tab"], "#dialog-save"),
    tab_from_the_last_button_wraps_to_the_first_field: (&["Tab", "Tab", "Tab", "Tab"], "#dialog-name"),
    shift_tab_from_the_first_field_wraps_to_the_last_button: (&["Shift+Tab"], "#dialog-save"),
    shift_tab_twice_goes_backwards: (&["Shift+Tab", "Shift+Tab"], "#dialog-cancel"),
    eight_tabs_go_round_twice: (&["Tab", "Tab", "Tab", "Tab", "Tab", "Tab", "Tab", "Tab"], "#dialog-name"),
});

#[laravel::test]
async fn escape_closes_and_returns_the_focus(app: Application) {
    app.visit("/dialog")
        .click("#open")
        .keys(":focus", "Escape")
        .assert_missing("#dialog")
        .assert_focused("#open")
        .assert_attribute_missing(":is(header)", "inert")
        .await;
}

#[laravel::test]
async fn cancel_closes_without_saving(app: Application) {
    app.visit("/dialog")
        .click("#open")
        .fill("dialog-name", "Ada")
        .click("#dialog-cancel")
        .assert_missing("#dialog")
        .assert_see_in("#saved-name", "not set")
        .assert_focused("#open")
        .await;
}

#[laravel::test]
async fn save_keeps_the_name_and_returns_the_focus(app: Application) {
    app.visit("/dialog")
        .click("#open")
        .fill("dialog-name", "Ada Lovelace")
        .click("#dialog-save")
        .assert_see_in("#saved-name", "Ada Lovelace")
        .assert_focused("#open")
        .await;
}

#[laravel::test]
async fn the_keyboard_alone_edits_the_name(app: Application) {
    app.visit("/dialog")
        .keys("#open", "Enter")
        .assert_focused("#dialog-name")
        .type_in_slowly("dialog-name", "Grace\t\t\t")
        .assert_focused("#dialog-save")
        .keys(":focus", "Enter")
        .assert_see_in("#saved-name", "Grace")
        .assert_focused("#open")
        .await;
}

#[laravel::test]
async fn reopening_shows_the_saved_name(app: Application) {
    app.visit("/dialog")
        .click("#open")
        .fill("dialog-name", "Ada")
        .click("#dialog-save")
        .click("#open")
        .assert_value("dialog-name", "Ada")
        .await;
}

#[laravel::test]
async fn escape_after_typing_discards_the_change(app: Application) {
    app.visit("/dialog")
        .click("#open")
        .fill("dialog-name", "Ada")
        .click("#dialog-save")
        .click("#open")
        .fill("dialog-name", "Someone else")
        .keys(":focus", "Escape")
        .assert_see_in("#saved-name", "Ada")
        .await;
}

#[laravel::test]
async fn the_button_after_the_opener_regains_tab_after_closing(app: Application) {
    app.visit("/dialog")
        .click("#open")
        .keys(":focus", "Escape")
        .keys(":focus", "Tab")
        .assert_focused("#after")
        .await;
}

#[laravel::test]
async fn the_native_dialog_closes_with_its_buttons_value(app: Application) {
    app.visit("/dialog")
        .click("#open-native")
        .assert_visible("#native")
        .click("#native-ok")
        .assert_missing("#native")
        .assert_see_in("#native-result", "Closed with ok")
        .await;
}

#[laravel::test]
async fn escape_closes_the_native_dialog_without_a_value(app: Application) {
    app.visit("/dialog")
        .click("#open-native")
        .assert_focused("#native-cancel")
        .keys(":focus", "Escape")
        .assert_missing("#native")
        .assert_see_in("#native-result", "Closed with nothing")
        .await;
}

#[laravel::test]
async fn the_native_dialog_is_modal(app: Application) {
    app.visit("/dialog")
        .click("#open-native")
        .assert_script("document.getElementById('native').matches(':modal')", true)
        .keys(":focus", "Tab")
        .assert_focused("#native-ok")
        .await;
}
