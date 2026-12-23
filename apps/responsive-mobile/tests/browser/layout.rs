//! Layouts that follow the window: the mode `matchMedia` reports, orientation, fluid type, a table
//! that turns into cards, container queries, and touch-sized targets.

use crate::support::*;

async fn mode(app: Application, (width, height): (u32, u32), mode: &str) {
    app.visit("/blank")
        .resize(width, height)
        .navigate("/")
        .assert_present("#layout-mode")
        .assert_see_in("#layout-mode", mode)
        .assert_attribute(":is(html)", "data-layout", mode)
        .await;
}

cases!(mode {
    a_small_phone_is_a_phone: ((320, 568), "phone"),
    the_widest_phone_is_a_phone: ((599, 800), "phone"),
    the_narrowest_tablet_is_a_tablet: ((600, 800), "tablet"),
    the_widest_tablet_is_a_tablet: ((1023, 800), "tablet"),
    the_narrowest_desktop_is_a_desktop: ((1024, 800), "desktop"),
    a_large_screen_is_a_desktop: ((1920, 1080), "desktop"),
});

#[laravel::test]
async fn the_mode_follows_each_resize_without_a_reload(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .execute("window.marker = 'kept'")
        .assert_see_in("#layout-mode", "phone")
        .resize(800, 800)
        .assert_see_in("#layout-mode", "tablet")
        .resize(1280, 800)
        .assert_see_in("#layout-mode", "desktop")
        .resize(375, 667)
        .assert_see_in("#layout-mode", "phone")
        .assert_script("window.marker", "kept")
        .assert_script("window.modeChanges", 4)
        .await;
}

#[laravel::test]
async fn a_resize_within_a_mode_changes_nothing(app: Application) {
    app.visit("/blank")
        .resize(700, 800)
        .navigate("/")
        .assert_present("#layout-mode")
        .resize(900, 800)
        .resize(1000, 700)
        .assert_see_in("#layout-mode", "tablet")
        .assert_script("window.modeChanges", 1)
        .await;
}

#[laravel::test]
async fn the_mode_survives_a_reload(app: Application) {
    app.visit("/blank").resize(PHONE.0, PHONE.1).navigate("/").assert_present("#layout-mode").refresh().assert_see_in("#layout-mode", "phone").await;
}

async fn orientation(app: Application, (width, height): (u32, u32), orientation: &str) {
    app.visit("/blank").resize(width, height).navigate("/").assert_present("#layout-mode").assert_see_in("#orientation", orientation).await;
}

cases!(orientation {
    a_phone_held_upright_is_portrait: ((375, 667), "portrait"),
    a_phone_on_its_side_is_landscape: ((667, 375), "landscape"),
    a_square_window_is_portrait: ((800, 800), "portrait"),
    a_window_one_pixel_wider_than_tall_is_landscape: ((801, 800), "landscape"),
});

#[laravel::test]
async fn turning_the_phone_turns_the_orientation(app: Application) {
    app.visit("/blank")
        .resize(375, 667)
        .navigate("/")
        .assert_present("#layout-mode")
        .assert_see_in("#orientation", "portrait")
        .resize(667, 375)
        .assert_see_in("#orientation", "landscape")
        .assert_see_in("#layout-mode", "tablet")
        .await;
}

async fn headline(app: Application, (width, height): (u32, u32), font: &str) {
    app.visit("/blank")
        .resize(width, height)
        .navigate("/")
        .assert_present("#layout-mode")
        .assert_script("getComputedStyle(document.getElementById('headline')).fontSize", font)
        .await;
}

cases!(headline {
    the_headline_stops_shrinking_on_a_phone: ((375, 667), "24px"),
    the_headline_grows_with_a_tablet: ((800, 800), "32px"),
    the_headline_grows_with_a_laptop: ((1280, 800), "41.6px"),
    the_headline_stops_growing_on_a_large_screen: ((1920, 1080), "48px"),
});

async fn trails(app: Application, (width, height): (u32, u32), cards: bool) {
    let page = app.visit("/blank")
        .resize(width, height)
        .navigate("/trails")
        .assert_present("#layout-mode")
        .await;
    if cards {
        page.assert_missing("#trails thead")
            .assert_script("getComputedStyle(document.querySelector('#ridge td'), '::before').content", "\"Trail: \"")
            .assert_script("getComputedStyle(document.getElementById('ridge')).display", "block")
            .await;
    } else {
        page.assert_visible("#trails thead")
            .assert_script("getComputedStyle(document.querySelector('#ridge td'), '::before').content", "none")
            .assert_script("getComputedStyle(document.getElementById('ridge')).display", "table-row")
            .await;
    }
    page.assert_see_in("#ridge", "Ridge loop").assert_see_in("#pass", "1400 m").await;
}

cases!(trails {
    a_phone_shows_the_trails_as_cards: ((375, 667), true),
    the_widest_card_layout_is_at_699: ((699, 800), true),
    the_table_starts_at_700: ((700, 800), false),
    a_laptop_shows_the_trails_as_a_table: ((1280, 800), false),
});

#[laravel::test]
async fn the_cards_label_each_value(app: Application) {
    let labels: String = app
        .visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/trails")
        .assert_present("#layout-mode").await
        .script("[...document.querySelectorAll('#lake td')].map((cell) => getComputedStyle(cell, '::before').content).join(' ')")
        .await;

    assert_eq!(labels, "\"Trail: \" \"Distance: \" \"Climb: \" \"Difficulty: \"");
}

#[laravel::test]
async fn the_cards_keep_the_rows_order(app: Application) {
    let order: String = app
        .visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/trails")
        .assert_present("#layout-mode").await
        .script("[...document.querySelectorAll('#trails tbody tr')].sort((a, b) => a.getBoundingClientRect().top - b.getBoundingClientRect().top).map((row) => row.id).join(' ')")
        .await;

    assert_eq!(order, "ridge lake pass");
}

async fn profiles(app: Application, (width, height): (u32, u32), narrow: &str, wide: &str) {
    app.visit("/blank")
        .resize(width, height)
        .navigate("/components")
        .assert_present("#layout-mode")
        .assert_script("getComputedStyle(document.getElementById('narrow-profile')).flexDirection", narrow)
        .assert_script("getComputedStyle(document.getElementById('wide-profile')).flexDirection", wide)
        .await;
}

cases!(profiles {
    on_a_laptop_only_the_wide_column_lays_out_in_a_row: ((1280, 800), "column", "row"),
    on_a_tablet_only_the_wide_column_lays_out_in_a_row: ((800, 800), "column", "row"),
    on_a_small_tablet_both_columns_stack: ((700, 800), "column", "column"),
    on_a_phone_both_columns_stack: ((375, 667), "column", "column"),
});

#[laravel::test]
async fn the_same_component_follows_its_container_not_the_window(app: Application) {
    let page = app.visit("/blank")
        .resize(DESKTOP.0, DESKTOP.1)
        .navigate("/components")
        .assert_present("#layout-mode")
        .await;
    let widths: (bool, bool) = page.script("['narrow-column', 'wide-column'].map((id) => document.getElementById(id).getBoundingClientRect().width > 420)").await;

    assert_eq!(widths, (false, true));
    page.assert_script("innerWidth", 1280).await;
}

#[laravel::test]
async fn widening_the_window_turns_the_wide_profile_into_a_row(app: Application) {
    app.visit("/blank")
        .resize(700, 800)
        .navigate("/components")
        .assert_present("#layout-mode")
        .assert_script("getComputedStyle(document.getElementById('wide-profile')).flexDirection", "column")
        .resize(1000, 800)
        .assert_script("getComputedStyle(document.getElementById('wide-profile')).flexDirection", "row")
        .await;
}

/// The smallest width or height of the targets that `selector` matches.
const SMALLEST: &str = "Math.min(...[...document.querySelectorAll(SELECTOR)].filter((target) => target.offsetParent !== null).flatMap((target) => { const box = target.getBoundingClientRect(); return [box.width, box.height]; }))";

async fn touch_targets(app: Application, url: &str, selector: &str) {
    let smallest: f64 = app
        .visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate(url)
        .assert_present("#layout-mode").await
        .script(&SMALLEST.replace("SELECTOR", &format!("'{selector}'")))
        .await;

    assert!(smallest >= 44.0, "the smallest of `{selector}` on {url} is {smallest}px");
}

cases!(touch_targets {
    the_tabs_are_big_enough_to_touch: ("/", ".tabbar a"),
    the_home_buttons_are_big_enough_to_touch: ("/", "main button:not(dialog button)"),
    the_component_buttons_are_big_enough_to_touch: ("/components", "main button"),
    the_settings_button_is_big_enough_to_touch: ("/settings", "main button"),
});

#[laravel::test]
async fn desktop_links_are_smaller_than_a_touch_target(app: Application) {
    let smallest: f64 = app
        .visit("/blank")
        .resize(DESKTOP.0, DESKTOP.1)
        .navigate("/")
        .assert_present("#layout-mode").await
        .script(&SMALLEST.replace("SELECTOR", "'#top-nav a'"))
        .await;

    assert!(smallest < 44.0, "the desktop links are {smallest}px, so the touch target check would catch them");
}

#[laravel::test]
async fn each_test_starts_at_the_default_size(app: Application) {
    app.visit("/").assert_script("[innerWidth, innerHeight]", serde_json::json!([1280, 720])).await;
}
