//! A toolbar with one tab stop that the arrow keys move, and a listbox whose active option the
//! arrow keys and type-ahead change.

use crate::support::*;

#[laravel::test]
async fn the_toolbar_has_one_tab_stop(app: Application) {
    app.visit("/toolbar")
        .assert_count("#toolbar [tabindex='0']", 1)
        .assert_attribute("#toolbar [data-style=bold]", "tabindex", "0")
        .assert_attribute("#toolbar [data-style=italic]", "tabindex", "-1")
        .await;
}

async fn arrows(app: Application, keys: &[&str], focused: &str) {
    app.visit("/toolbar")
        .keys("#toolbar [data-style=bold]", keys.to_vec())
        .assert_focused(&format!("#toolbar [data-style={focused}]"))
        .assert_attribute(&format!("#toolbar [data-style={focused}]"), "tabindex", "0")
        .assert_count("#toolbar [tabindex='0']", 1)
        .await;
}

cases!(arrows {
    right_moves_to_italic: (&["ArrowRight"], "italic"),
    right_twice_moves_to_underline: (&["ArrowRight", "ArrowRight"], "underline"),
    right_from_the_end_wraps_to_bold: (&["End", "ArrowRight"], "bold"),
    left_from_bold_wraps_to_the_end: (&["ArrowLeft"], "strike"),
    end_jumps_to_the_last: (&["End"], "strike"),
    home_jumps_to_the_first: (&["End", "Home"], "bold"),
    up_and_down_do_nothing: (&["ArrowDown", "ArrowUp"], "bold"),
});

#[laravel::test]
async fn tab_leaves_the_toolbar_in_one_step(app: Application) {
    app.visit("/toolbar")
        .keys("#toolbar [data-style=bold]", ["ArrowRight", "Tab"])
        .assert_focused("#after-toolbar")
        .await;
}

#[laravel::test]
async fn shift_tab_returns_to_the_last_button_used(app: Application) {
    app.visit("/toolbar")
        .keys("#toolbar [data-style=bold]", ["ArrowRight", "ArrowRight", "Tab"])
        .keys(":focus", "Shift+Tab")
        .assert_focused("#toolbar [data-style=underline]")
        .await;
}

#[laravel::test]
async fn space_presses_a_button(app: Application) {
    app.visit("/toolbar")
        .keys("#toolbar [data-style=bold]", ["ArrowRight", " "])
        .assert_aria_attribute("#toolbar [data-style=italic]", "pressed", "true")
        .assert_attribute_contains("#sample", "class", "italic")
        .keys(":focus", " ")
        .assert_aria_attribute("#toolbar [data-style=italic]", "pressed", "false")
        .assert_attribute_doesnt_contain("#sample", "class", "italic")
        .await;
}

#[laravel::test]
async fn clicking_a_button_moves_the_tab_stop_to_it(app: Application) {
    app.visit("/toolbar")
        .click("#toolbar [data-style=underline]")
        .assert_aria_attribute("#toolbar [data-style=underline]", "pressed", "true")
        .assert_attribute("#toolbar [data-style=underline]", "tabindex", "0")
        .assert_attribute("#toolbar [data-style=bold]", "tabindex", "-1")
        .await;
}

#[laravel::test]
async fn several_styles_stay_pressed(app: Application) {
    app.visit("/toolbar")
        .click("#toolbar [data-style=bold]")
        .click("#toolbar [data-style=strike]")
        .assert_attribute("#sample", "class", "bold strike")
        .await;
}

#[laravel::test]
async fn the_toolbar_is_labelled(app: Application) {
    app.visit("/toolbar")
        .assert_attribute("#toolbar", "role", "toolbar")
        .assert_aria_attribute("#toolbar", "label", "Formatting")
        .await;
}

async fn listbox(app: Application, keys: &[&str], chosen: &str) {
    let id = format!("fruit-{}", chosen.to_lowercase());

    app.visit("/toolbar")
        .keys("#fruit", keys.to_vec())
        .assert_focused("#fruit")
        .assert_aria_attribute("#fruit", "activedescendant", &id)
        .assert_aria_attribute(&format!("#{id}"), "selected", "true")
        .assert_count("#fruit [aria-selected=true]", 1)
        .assert_see_in("#fruit-choice", &format!("Chosen: {chosen}"))
        .await;
}

cases!(listbox {
    down_chooses_the_next_option: (&["ArrowDown"], "Banana"),
    down_skips_a_disabled_option: (&["End", "ArrowUp"], "Cherry"),
    down_from_cherry_skips_date: (&["ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown"], "Elderberry"),
    up_from_the_first_stays: (&["ArrowUp"], "Apple"),
    down_from_the_last_stays: (&["End", "ArrowDown"], "Elderberry"),
    home_chooses_the_first: (&["End", "Home"], "Apple"),
    a_letter_jumps_to_its_first_option: (&["c"], "Cherry"),
    two_letters_narrow_the_jump: (&["b", "l"], "Blueberry"),
    one_b_jumps_to_banana: (&["b"], "Banana"),
    a_disabled_options_letter_finds_nothing: (&["d"], "Apple"),
    a_letter_without_options_keeps_the_choice: (&["z"], "Apple"),
});

#[laravel::test]
async fn clicking_an_option_chooses_it(app: Application) {
    app.visit("/toolbar")
        .click("#fruit-cherry")
        .assert_see_in("#fruit-choice", "Chosen: Cherry")
        .assert_aria_attribute("#fruit", "activedescendant", "fruit-cherry")
        .await;
}

#[laravel::test]
async fn the_date_option_reads_as_disabled(app: Application) {
    app.visit("/toolbar")
        .assert_disabled("#fruit-date")
        .assert_enabled("#fruit-cherry")
        .assert_aria_attribute("#fruit-date", "disabled", "true")
        .await;
}
