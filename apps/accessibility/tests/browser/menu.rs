//! A menu button: the arrow keys open it and move through its items, Escape closes it and returns
//! the focus, and a disabled item is skipped.

use crate::support::*;

fn item(label: &str) -> String {
    format!("#actions-menu [data-action={label}]")
}

#[laravel::test]
async fn the_menu_starts_closed(app: Application) {
    app.visit("/menu")
        .await
        .assert_missing("#actions-menu")
        .assert_aria_attribute("#actions", "expanded", "false")
        .assert_aria_attribute("#actions", "haspopup", "menu")
        .await;
}

async fn opens_with(app: Application, key: &str, focused: &str) {
    app.visit("/menu")
        .await
        .keys("#actions", key)
        .assert_visible("#actions-menu")
        .assert_aria_attribute("#actions", "expanded", "true")
        .assert_focused(&item(focused))
        .await;
}

cases!(opens_with {
    down_opens_on_the_first_item: ("ArrowDown", "Copied"),
    up_opens_on_the_last_item: ("ArrowUp", "Deleted"),
    enter_opens_on_the_first_item: ("Enter", "Copied"),
    space_opens_on_the_first_item: (" ", "Copied"),
});

async fn moves(app: Application, keys: &[&str], focused: &str) {
    app.visit("/menu")
        .await
        .keys("#actions", "ArrowDown")
        .press_keys(keys.to_vec())
        .assert_focused(&item(focused))
        .await;
}

cases!(moves {
    down_moves_to_rename: (&["ArrowDown"], "Renamed"),
    down_skips_the_disabled_move: (&["ArrowDown", "ArrowDown"], "Deleted"),
    down_from_the_last_wraps: (&["ArrowDown", "ArrowDown", "ArrowDown"], "Copied"),
    up_from_the_first_wraps: (&["ArrowUp"], "Deleted"),
    end_jumps_to_the_last_item: (&["End"], "Deleted"),
    home_jumps_to_the_first_item: (&["End", "Home"], "Copied"),
});

async fn runs(app: Application, keys: &[&str], action: &str) {
    app.visit("/menu")
        .await
        .keys("#actions", "ArrowDown")
        .press_keys(keys.to_vec())
        .assert_see_in("#last-action", action)
        .assert_missing("#actions-menu")
        .assert_focused("#actions")
        .await;
}

cases!(runs {
    enter_runs_copy: (&["Enter"], "Copied"),
    space_runs_rename: (&["ArrowDown", " "], "Renamed"),
    enter_runs_delete: (&["End", "Enter"], "Deleted"),
});

#[laravel::test]
async fn escape_closes_and_returns_the_focus(app: Application) {
    app.visit("/menu")
        .await
        .keys("#actions", ["ArrowDown", "ArrowDown"])
        .press_keys("Escape")
        .assert_missing("#actions-menu")
        .assert_focused("#actions")
        .assert_aria_attribute("#actions", "expanded", "false")
        .assert_see_nothing_in("#last-action")
        .await;
}

#[laravel::test]
async fn tab_closes_and_moves_on(app: Application) {
    app.visit("/menu")
        .await
        .keys("#actions", "ArrowDown")
        .press_keys("Tab")
        .assert_missing("#actions-menu")
        .assert_focused("#elsewhere")
        .await;
}

#[laravel::test]
async fn clicking_an_item_runs_it(app: Application) {
    app.visit("/menu")
        .await
        .click("#actions")
        .click(&item("Renamed"))
        .assert_see_in("#last-action", "Renamed")
        .assert_missing("#actions-menu")
        .await;
}

/// A step won't click an element with `aria-disabled="true"`, as a person can, so the test checks
/// that the item reads as disabled.
#[laravel::test]
async fn the_move_item_reads_as_disabled(app: Application) {
    app.visit("/menu")
        .await
        .click("#actions")
        .assert_disabled(&item("Moved"))
        .assert_enabled(&item("Renamed"))
        .await;
}

#[laravel::test]
async fn clicking_elsewhere_closes_the_menu(app: Application) {
    app.visit("/menu")
        .await
        .click("#actions")
        .click("#elsewhere")
        .assert_missing("#actions-menu")
        .assert_aria_attribute("#actions", "expanded", "false")
        .await;
}

#[laravel::test]
async fn clicking_the_button_again_closes_the_menu(app: Application) {
    app.visit("/menu")
        .await
        .click("#actions")
        .assert_visible("#actions-menu")
        .click("#actions")
        .assert_missing("#actions-menu")
        .await;
}
