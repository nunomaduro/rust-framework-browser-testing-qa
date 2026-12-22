//! The skip link, the tab order of the page's top, and the current page in the navigation.

use crate::support::*;

#[laravel::test]
async fn the_first_tab_reaches_the_skip_link(app: Application) {
    app.visit("/")
        .keys(":is(body)", "Tab")
        .assert_focused(".skip")
        .assert_see("Skip to main content")
        .await;
}

#[laravel::test]
async fn the_skip_link_waits_off_screen_until_focused(app: Application) {
    app.visit("/")
        .assert_script("document.querySelector('.skip').getBoundingClientRect().right < 0", true)
        .keys(":is(body)", "Tab")
        .assert_script("document.querySelector('.skip').getBoundingClientRect().left >= 0", true)
        .await;
}

#[laravel::test]
async fn enter_on_the_skip_link_moves_the_focus_to_the_content(app: Application) {
    app.visit("/")
        .keys(":is(body)", "Tab")
        .keys(":focus", "Enter")
        .assert_fragment_is("main")
        .assert_focused("#main")
        .await;
}

#[laravel::test]
async fn tab_after_skipping_reaches_the_contents_first_link(app: Application) {
    app.visit("/")
        .keys(":is(body)", "Tab")
        .keys(":focus", "Enter")
        .keys(":focus", "Tab")
        .assert_focused("main a[href='/booking']")
        .await;
}

#[laravel::test]
async fn tab_without_skipping_walks_the_navigation(app: Application) {
    app.visit("/")
        .keys(":is(body)", "Tab")
        .keys(":focus", "Tab")
        .assert_focused("nav a[href='/']")
        .keys(":focus", "Tab")
        .assert_focused("nav a[href='/dialog']")
        .keys(":focus", "Shift+Tab")
        .assert_focused("nav a[href='/']")
        .await;
}

#[laravel::test]
async fn enter_on_a_navigation_link_follows_it(app: Application) {
    app.visit("/")
        .keys(":is(body)", "Tab")
        .keys(":focus", ["Tab", "Tab", "Enter"])
        .assert_path_is("/dialog")
        .assert_see("Edit name")
        .await;
}

async fn current(app: Application, path: &str, link: &str) {
    app.visit(path)
        .assert_aria_attribute(&format!("nav a[href='{link}']"), "current", "page")
        .assert_count("nav [aria-current]", 1)
        .await;
}

cases!(current {
    home_is_current_on_the_home_page: ("/", "/"),
    dialog_is_current_on_its_page: ("/dialog", "/dialog"),
    toolbar_is_current_on_its_page: ("/toolbar", "/toolbar"),
    menu_is_current_on_its_page: ("/menu", "/menu"),
    combobox_is_current_on_its_page: ("/combobox", "/combobox"),
    live_regions_are_current_on_their_page: ("/live", "/live"),
    booking_is_current_on_its_page: ("/booking", "/booking"),
});

async fn skips_everywhere(app: Application, path: &str) {
    app.visit(path)
        .keys(":is(body)", "Tab")
        .assert_focused(".skip")
        .keys(":focus", "Enter")
        .assert_focused("#main")
        .assert_path_is(path)
        .await;
}

cases!(skips_everywhere {
    the_dialog_page_has_a_skip_link: ("/dialog"),
    the_toolbar_page_has_a_skip_link: ("/toolbar"),
    the_booking_page_has_a_skip_link: ("/booking"),
});

#[laravel::test]
async fn the_page_has_its_landmarks(app: Application) {
    app.visit("/")
        .assert_aria_attribute(":is(nav)", "label", "Main")
        .assert_present("main#main")
        .assert_present(":is(header)")
        .assert_present(":is(footer)")
        .assert_attribute(":is(html)", "lang", "en")
        .assert_title("Home · Accessible")
        .await;
}
