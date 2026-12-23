//! Navigation that changes with the window: a bottom tab bar on phones and links in the header
//! elsewhere, a sticky header that anchors don't hide behind, and filters in a sheet or a popover.

use crate::support::*;

async fn tab_bar(app: Application, (width, height): (u32, u32), phone: bool) {
    let page = app.visit("/blank")
        .resize(width, height)
        .navigate("/")
        .assert_present("#layout-mode")
        .await;
    if phone {
        page.assert_visible("#tabbar").assert_missing("#top-nav").await;
    } else {
        page.assert_missing("#tabbar").assert_visible("#top-nav").await;
    }
}

cases!(tab_bar {
    a_phone_gets_the_tab_bar: ((375, 667), true),
    the_widest_phone_gets_the_tab_bar: ((599, 800), true),
    a_tablet_gets_the_header_links: ((600, 800), false),
    a_laptop_gets_the_header_links: ((1280, 800), false),
});

async fn tabs(app: Application, tab: &str, path: &str) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .click(&format!("#tabbar a[href='{path}']"))
        .assert_path_is(path)
        .assert_attribute(&format!("#tabbar a[href='{path}']"), "aria-current", "page")
        .assert_see_in("#tabbar [aria-current=page]", tab)
        .assert_count("#tabbar [aria-current=page]", 1)
        .await;
}

cases!(tabs {
    the_trails_tab_opens_the_trails: ("Trails", "/trails"),
    the_components_tab_opens_the_components: ("Components", "/components"),
    the_settings_tab_opens_the_settings: ("Settings", "/settings"),
    the_home_tab_opens_home: ("Home", "/"),
});

#[laravel::test]
async fn clicking_a_label_on_a_phone_uses_the_visible_tab(app: Application) {
    app.visit("/blank").resize(PHONE.0, PHONE.1).navigate("/").assert_present("#layout-mode").click("Trails").assert_path_is("/trails").await;
}

#[laravel::test]
async fn clicking_a_label_on_a_laptop_uses_the_header_link(app: Application) {
    app.visit("/blank").resize(DESKTOP.0, DESKTOP.1).navigate("/").assert_present("#layout-mode").click("Trails").assert_path_is("/trails").assert_missing("#tabbar").await;
}

#[laravel::test]
async fn the_tab_bar_never_covers_the_end_of_the_page(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .execute("window.scrollTo(0, document.documentElement.scrollHeight)")
        .assert_script(
            "(() => { const last = document.getElementById('last').getBoundingClientRect(); \
             return document.elementFromPoint(last.left + 5, last.top + last.height / 2)?.id; })()",
            "last",
        )
        .await;
}

#[laravel::test]
async fn the_tab_bar_stays_at_the_bottom_while_scrolling(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .execute("window.scrollTo(0, 2000)")
        .assert_script("Math.round(document.getElementById('tabbar').getBoundingClientRect().bottom)", 667)
        .await;
}

#[laravel::test]
async fn the_header_stays_at_the_top_while_scrolling(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .execute("window.scrollTo(0, 1500)")
        .assert_script("document.querySelector('header').getBoundingClientRect().top", 0)
        .assert_visible("#logo")
        .await;
}

async fn anchors(app: Application, (width, height): (u32, u32), link: &str, target: &str) {
    app.visit("/blank")
        .resize(width, height)
        .navigate("/")
        .assert_present("#layout-mode")
        .click(link)
        .assert_fragment_is(target)
        .assert_script(
            &format!(
                "document.getElementById('{target}').getBoundingClientRect().top >= document.querySelector('header').getBoundingClientRect().bottom"
            ),
            true,
        )
        .await;
}

cases!(anchors {
    the_gear_anchor_clears_the_header_on_a_laptop: ((1280, 800), "#jump-gear", "gear"),
    the_weather_anchor_clears_the_header_on_a_laptop: ((1280, 800), "#jump-weather", "weather"),
});

/// On a phone the links sit under the tab bar, so the click scrolls them clear first, as a person
/// would.
#[laravel::test]
async fn the_gear_anchor_clears_the_header_on_a_phone(app: Application) {
    anchors(app, (375, 667), "#jump-gear", "gear").await;
}

/// The weather link also wraps across two lines on a phone.
#[laravel::test]
async fn the_weather_anchor_clears_the_header_on_a_phone(app: Application) {
    anchors(app, (375, 667), "#jump-weather", "weather").await;
}

async fn fragments(app: Application, target: &str) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate(&format!("/#{target}"))
        .assert_present("#layout-mode")
        .assert_script(
            &format!(
                "document.getElementById('{target}').getBoundingClientRect().top >= document.querySelector('header').getBoundingClientRect().bottom"
            ),
            true,
        )
        .assert_script("window.scrollY > 0", true)
        .await;
}

cases!(fragments {
    opening_the_gear_fragment_clears_the_header_on_a_phone: ("gear"),
    opening_the_weather_fragment_clears_the_header_on_a_phone: ("weather"),
});

#[laravel::test]
async fn filters_open_as_a_sheet_on_a_phone(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .press("Filters")
        .assert_visible("#filters")
        .assert_script("document.getElementById('filters').matches(':modal')", true)
        .assert_script("Math.round(document.getElementById('filters').getBoundingClientRect().bottom)", 667)
        .assert_script("Math.round(document.getElementById('filters').getBoundingClientRect().width)", 375)
        .await;
}

#[laravel::test]
async fn filters_open_as_a_popover_on_a_laptop(app: Application) {
    app.visit("/blank")
        .resize(DESKTOP.0, DESKTOP.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .press("Filters")
        .assert_visible("#filters")
        .assert_script("document.getElementById('filters').matches(':modal')", false)
        .assert_script(
            "document.getElementById('filters').getBoundingClientRect().top >= document.getElementById('filters-button').getBoundingClientRect().bottom",
            true,
        )
        .assert_script("Math.round(document.getElementById('filters').getBoundingClientRect().width) < 400", true)
        .await;
}

async fn closes(app: Application, (width, height): (u32, u32)) {
    app.visit("/blank")
        .resize(width, height)
        .navigate("/")
        .assert_present("#layout-mode")
        .press("Filters")
        .check("open")
        .press("Apply")
        .assert_missing("#filters")
        .assert_checked("open")
        .await;
}

cases!(closes {
    applying_closes_the_sheet_on_a_phone: ((375, 667)),
    applying_closes_the_popover_on_a_laptop: ((1280, 800)),
});

#[laravel::test]
async fn the_page_behind_the_sheet_cant_be_used(app: Application) {
    app.visit("/blank")
        .resize(PHONE.0, PHONE.1)
        .navigate("/")
        .assert_present("#layout-mode")
        .press("Filters")
        // The sheet's backdrop, which belongs to the dialog, takes the point over the page...
        .assert_script("document.elementFromPoint(20, 100) === document.getElementById('filters')", true)
        .await;
}
