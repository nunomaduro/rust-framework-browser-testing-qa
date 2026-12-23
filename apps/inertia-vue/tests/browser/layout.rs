//! The layout every page keeps: it mounts once per document, and its state lives across visits.

use crate::support::*;

#[laravel::test]
async fn the_layout_mounts_once_across_visits(app: Application) {
    app.visit("/")
        .execute("window.marker = 'kept'")
        .click("#entry-1 a")
        .assert_path_is("/entries/1")
        .click("Settings")
        .assert_path_is("/settings")
        .click("New entry")
        .assert_path_is("/entries/create")
        .click("Entries")
        .assert_path_is("/")
        .assert_script("window.layoutMounts", 1)
        .assert_script("window.marker", "kept")
        // The first page load counts as one...
        .assert_script("window.inertiaVisits", 5)
        .await;
}

async fn keeps_the_scratchpad(app: Application, link: &str, path: &str) {
    app.visit("/")
        .type_in_slowly("scratch", "remember me")
        .click(link)
        .assert_path_is(path)
        .assert_value("scratch", "remember me")
        .assert_see_in("#scratch-length", "11 characters")
        .assert_script("window.layoutMounts", 1)
        .await;
}

cases!(keeps_the_scratchpad {
    the_scratchpad_survives_a_visit_to_settings: ("Settings", "/settings"),
    the_scratchpad_survives_a_visit_to_live: ("Live", "/live"),
    the_scratchpad_survives_a_visit_to_a_new_entry: ("New entry", "/entries/create"),
    the_scratchpad_survives_a_bookmark: ("Bookmark 3", "/entries/3"),
    the_scratchpad_survives_an_entry_link: ("#entry-2 a", "/entries/2"),
});

#[laravel::test]
async fn the_scratchpad_survives_back_and_forward(app: Application) {
    app.visit("/")
        .click("Settings")
        .assert_path_is("/settings")
        .type_in_slowly("scratch", "still here")
        .back()
        .assert_path_is("/")
        .assert_value("scratch", "still here")
        .forward()
        .assert_path_is("/settings")
        .assert_value("scratch", "still here")
        .await;
}

#[laravel::test]
async fn the_scratchpad_survives_saving_a_form(app: Application) {
    app.visit("/settings")
        .type_in_slowly("scratch", "kept")
        .press("Save settings")
        .assert_see_in("#toast", "Settings saved.")
        .assert_value("scratch", "kept")
        .assert_script("window.layoutMounts", 1)
        .await;
}

#[laravel::test]
async fn a_full_reload_starts_the_layout_over(app: Application) {
    app.visit("/")
        .execute("window.marker = 'kept'")
        .type_in_slowly("scratch", "gone soon")
        .refresh()
        .assert_script("typeof window.marker", "undefined")
        .assert_value("scratch", "")
        .assert_script("window.layoutMounts", 1)
        .await;
}

async fn titles(app: Application, url: &str, title: &str) {
    app.visit(url).assert_title(title).await;
}

cases!(titles {
    the_entries_page_has_its_title: ("/", "Entries - Field notes"),
    an_entry_has_its_own_title: ("/entries/7", "Entry 7 - Field notes"),
    the_new_entry_page_has_its_title: ("/entries/create", "New entry - Field notes"),
    the_settings_page_has_its_title: ("/settings", "Settings - Field notes"),
    the_live_page_has_its_title: ("/live", "Live - Field notes"),
});

#[laravel::test]
async fn the_title_changes_with_a_client_side_visit(app: Application) {
    app.visit("/")
        .execute("window.marker = 'kept'")
        .click("#entry-2 a")
        .assert_title("Entry 2 - Field notes")
        .back()
        .assert_title("Entries - Field notes")
        .assert_script("window.marker", "kept")
        .await;
}

async fn bookmarks(app: Application, number: u32) {
    app.visit("/live")
        .click(&format!("Bookmark {number}"))
        .assert_path_is(&format!("/entries/{number}"))
        .assert_see_in("#body", &format!("Notes for day {number}."))
        .await;
}

cases!(bookmarks {
    the_first_bookmark_opens_its_entry: (1),
    a_bookmark_in_view_opens_its_entry: (4),
    a_bookmark_past_the_window_opens_its_entry: (40),
});

#[laravel::test]
async fn the_layout_shows_on_every_page(app: Application) {
    let page = app.visit("/").await;
    for path in ["/entries/5", "/entries/create", "/settings", "/live"] {
        page.navigate(path).assert_present("#sidebar").assert_present("#scratch").await;
    }
}
