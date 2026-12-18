use crate::support::*;

/// The page reports the last key it saw, with its modifiers.
async fn reports_key(app: Application, key: &str, shown: &str) {
    app.visit("/keyboard")
        .await
        .keys(":is(h1)", key)
        .assert_see_in("#last-key", &format!("Last key: {shown}"))
        .await;
}

cases!(reports_key {
    a_letter: ("a", "a"),
    a_digit: ("7", "7"),
    enter: ("Enter", "Enter"),
    an_arrow: ("ArrowDown", "ArrowDown"),
    shift_with_tab: ("Shift+Tab", "Shift+Tab"),
    control_with_a_letter: ("Control+b", "Control+b"),
    alt_with_a_letter: ("Alt+x", "Alt+x"),
});

#[laravel::test]
async fn control_k_opens_the_palette(app: Application) {
    app.visit("/keyboard")
        .await
        .keys(":is(h1)", "Control+k")
        .assert_see_in("#shortcut", "Opened the command palette")
        .await;
}

#[laravel::test]
async fn slash_focuses_the_search(app: Application) {
    app.visit("/keyboard")
        .await
        .assert_not_focused("#search")
        .keys(":is(h1)", "/")
        .assert_focused("#search")
        .assert_value("search", "")
        .await;
}

#[laravel::test]
async fn slash_types_in_a_focused_field(app: Application) {
    app.visit("/keyboard")
        .await
        .type_slowly("search", "a/b")
        .assert_value("search", "a/b")
        .assert_see_in("#typed", "Typed: a/b")
        .await;
}

#[laravel::test]
async fn escape_leaves_the_field(app: Application) {
    app.visit("/keyboard")
        .await
        .keys("#search", "Escape")
        .assert_not_focused("#search")
        .assert_see_in("#shortcut", "Escaped")
        .await;
}

#[laravel::test]
async fn focusing_the_combobox_opens_its_list(app: Application) {
    app.visit("/keyboard")
        .await
        .assert_missing("#options")
        .click("#list-input")
        .assert_visible("#options")
        .assert_aria_attribute("#list-input", "expanded", "true")
        .await;
}

/// Arrow keys move the active option, and Enter picks it.
async fn picks_fruit(app: Application, keys: &[&str], fruit: &str) {
    let mut all = keys.to_vec();
    all.push("Enter");
    app.visit("/keyboard")
        .await
        .keys("#list-input", all)
        .assert_value("list-input", fruit)
        .assert_see_in("#picked", &format!("Picked {fruit}"))
        .assert_missing("#options")
        .assert_aria_attribute("#list-input", "expanded", "false")
        .await;
}

cases!(picks_fruit {
    one_down_picks_apple: (&["ArrowDown"], "Apple"),
    two_down_picks_banana: (&["ArrowDown", "ArrowDown"], "Banana"),
    four_down_picks_date: (&["ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown"], "Date"),
    past_the_end_stays_on_date: (&["ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown"], "Date"),
    down_then_up_picks_banana: (&["ArrowDown", "ArrowDown", "ArrowDown", "ArrowUp"], "Banana"),
});

#[laravel::test]
async fn the_active_option_is_marked(app: Application) {
    app.visit("/keyboard")
        .await
        .keys("#list-input", ["ArrowDown", "ArrowDown", "ArrowDown"])
        .assert_attribute("#list-input", "aria-activedescendant", "option-2")
        .assert_aria_attribute("#option-2", "selected", "true")
        .assert_aria_attribute("#option-0", "selected", "false")
        .await;
}

#[laravel::test]
async fn enter_without_an_option_picks_nothing(app: Application) {
    app.visit("/keyboard")
        .await
        .keys("#list-input", "Enter")
        .assert_see_in("#picked", "Nothing picked")
        .assert_visible("#options")
        .await;
}

#[laravel::test]
async fn tab_moves_the_focus_from_search_to_the_combobox(app: Application) {
    app.visit("/keyboard")
        .await
        .keys("#search", "Tab")
        .assert_focused("#list-input")
        .assert_visible("#options")
        .await;
}

#[laravel::test]
async fn typing_unicode_one_key_at_a_time(app: Application) {
    app.visit("/keyboard")
        .await
        .type_slowly("search", "café ☕")
        .assert_value("search", "café ☕")
        .assert_see_in("#typed", "Typed: café ☕")
        .await;
}
