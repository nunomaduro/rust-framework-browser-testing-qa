use crate::support::*;

/// The layout follows the viewport's width.
async fn layout(app: Application, width: u32, height: u32, wide: bool) {
    let page = app
        .visit("/responsive")
        .await
        .resize(width, height)
        .assert_see_in("#size", &format!("{width}x{height}"));
    if wide {
        page.assert_visible("#wide").assert_missing("#narrow").assert_missing("#hamburger").await;
    } else {
        page.assert_visible("#narrow").assert_missing("#wide").assert_visible("#hamburger").await;
    }
}

cases!(layout {
    a_desktop_viewport: (1280, 800, true),
    a_laptop_viewport: (1024, 768, true),
    just_above_the_breakpoint: (601, 700, true),
    at_the_breakpoint: (600, 700, false),
    a_tablet_viewport: (480, 800, false),
    a_phone_viewport: (375, 667, false),
});

#[laravel::test]
async fn the_hamburger_opens_the_drawer(app: Application) {
    app.visit("/responsive")
        .await
        .resize(375, 667)
        .assert_missing("#drawer")
        .press("Menu")
        .assert_visible("#drawer")
        .assert_aria_attribute("#hamburger", "expanded", "true")
        .press("Menu")
        .assert_missing("#drawer")
        .assert_aria_attribute("#hamburger", "expanded", "false")
        .await;
}

#[laravel::test]
async fn the_hamburger_cannot_be_pressed_on_a_wide_screen(app: Application) {
    app.visit("/responsive")
        .await
        .resize(1280, 800)
        .assert_missing("#hamburger")
        .resize(375, 667)
        .press("Menu")
        .assert_visible("#drawer")
        .await;
}

#[laravel::test]
async fn resizing_back_and_forth(app: Application) {
    app.visit("/responsive")
        .await
        .resize(375, 667)
        .assert_visible("#narrow")
        .resize(1280, 800)
        .assert_visible("#wide")
        .resize(375, 667)
        .assert_visible("#narrow")
        .await;
}

#[laravel::test]
async fn the_viewport_size_survives_a_reload(app: Application) {
    app.visit("/responsive")
        .await
        .resize(500, 600)
        .refresh()
        .assert_see_in("#size", "500x600")
        .assert_visible("#narrow")
        .await;
}

#[laravel::test]
async fn each_test_starts_with_the_default_viewport(app: Application) {
    let page = app.visit("/responsive").await;
    let width = page.script("innerWidth").await;

    assert!(width.as_u64().unwrap() > 600, "the default viewport is {width} wide");
}
