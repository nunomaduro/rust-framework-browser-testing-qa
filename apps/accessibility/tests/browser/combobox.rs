//! A combobox that suggests cities as you type, announces how many it found, and lets the arrow
//! keys choose one without moving the focus off the input.

use crate::support::*;

async fn suggests(app: Application, text: &str, count: usize, announced: &str) {
    app.visit("/combobox")
        .type_in_slowly("city", text)
        .assert_count("#city-options [role=option]", count)
        .assert_see_in("#city-count", announced)
        .await;
}

cases!(suggests {
    a_suggests_three_cities: ("A", 3, "3 cities found"),
    b_suggests_three_cities: ("b", 3, "3 cities found"),
    ber_suggests_two_cities: ("Ber", 2, "2 cities found"),
    lon_suggests_one_city: ("Lon", 1, "1 city found"),
    l_suggests_three_cities: ("l", 3, "3 cities found"),
    x_suggests_none: ("x", 0, "0 cities found"),
});

#[laravel::test]
async fn the_list_opens_with_matches(app: Application) {
    app.visit("/combobox")
        .type_in_slowly("city", "Be")
        .assert_visible("#city-options")
        .assert_aria_attribute("city", "expanded", "true")
        .assert_see_in("#city-options", "Berlin")
        .assert_see_in("#city-options", "Bern")
        .assert_dont_see_in("#city-options", "Barcelona")
        .await;
}

#[laravel::test]
async fn no_matches_close_the_list(app: Application) {
    app.visit("/combobox")
        .type_in_slowly("city", "Bx")
        .assert_missing("#city-options")
        .assert_aria_attribute("city", "expanded", "false")
        .await;
}

#[laravel::test]
async fn down_highlights_without_moving_the_focus(app: Application) {
    app.visit("/combobox")
        .type_in_slowly("city", "B")
        .keys(":focus", "ArrowDown")
        .assert_focused("city")
        .assert_aria_attribute("city", "activedescendant", "city-0")
        .assert_aria_attribute("#city-0", "selected", "true")
        .keys(":focus", "ArrowDown")
        .assert_aria_attribute("city", "activedescendant", "city-1")
        .assert_aria_attribute("#city-0", "selected", "false")
        .await;
}

async fn picks(app: Application, text: &str, keys: &[&str], city: &str) {
    app.visit("/combobox")
        .type_in_slowly("city", text)
        .keys(":focus", keys.to_vec())
        .assert_value("city", city)
        .assert_see_in("#city-chosen", &format!("Chosen: {city}"))
        .assert_missing("#city-options")
        .assert_attribute_missing("city", "aria-activedescendant")
        .await;
}

cases!(picks {
    enter_picks_the_first: ("B", &["ArrowDown", "Enter"], "Barcelona"),
    enter_picks_the_second: ("B", &["ArrowDown", "ArrowDown", "Enter"], "Berlin"),
    up_wraps_to_the_last: ("B", &["ArrowUp", "Enter"], "Bern"),
    down_wraps_to_the_first: ("L", &["ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown", "Enter"], "Lisbon"),
    up_from_the_first_wraps_to_the_last: ("L", &["ArrowDown", "ArrowUp", "Enter"], "Lyon"),
});

#[laravel::test]
async fn enter_without_a_highlight_picks_nothing(app: Application) {
    app.visit("/combobox")
        .type_in_slowly("city", "B")
        .keys(":focus", "Enter")
        .assert_value("city", "B")
        .assert_see_in("#city-chosen", "No city chosen.")
        .await;
}

#[laravel::test]
async fn escape_closes_then_clears(app: Application) {
    app.visit("/combobox")
        .type_in_slowly("city", "B")
        .keys(":focus", "Escape")
        .assert_missing("#city-options")
        .assert_value("city", "B")
        .keys(":focus", "Escape")
        .assert_value("city", "")
        .await;
}

#[laravel::test]
async fn clicking_an_option_picks_it(app: Application) {
    app.visit("/combobox")
        .type_in_slowly("city", "Ly")
        .click("Lyon")
        .assert_value("city", "Lyon")
        .assert_see_in("#city-chosen", "Chosen: Lyon")
        .assert_focused("city")
        .await;
}

#[laravel::test]
async fn typing_more_narrows_the_list(app: Application) {
    app.visit("/combobox")
        .type_in_slowly("city", "L")
        .assert_count("#city-options [role=option]", 3)
        .type_in_slowly("city", "y")
        .assert_count("#city-options [role=option]", 1)
        .assert_see_in("#city-count", "1 city found")
        .await;
}

#[laravel::test]
async fn clearing_the_input_silences_the_count(app: Application) {
    app.visit("/combobox")
        .type_in_slowly("city", "B")
        .clear("city")
        .assert_see_nothing_in("#city-count")
        .assert_missing("#city-options")
        .await;
}
