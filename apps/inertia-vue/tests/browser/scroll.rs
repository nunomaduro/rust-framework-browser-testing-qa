//! Scroll restoration for the window and the layout's scroll region, "Load more" merging entries
//! in, and stats loaded once they scroll into view.

use crate::support::*;

/// A function that scrolls the sidebar, the layout's scroll region, so that the bookmark at an
/// index is near its top, and returns the scroll position.
const SCROLL_SIDEBAR_TO: &str = "((index) => { const sidebar = document.getElementById('sidebar'); \
    const link = [...sidebar.querySelectorAll('a')][index]; \
    sidebar.scrollTop = link.offsetTop - sidebar.offsetTop - 40; return sidebar.scrollTop; })";

#[laravel::test]
async fn a_new_page_starts_at_the_top(app: Application) {
    app.visit("/")
        .execute("window.scrollTo(0, 900)")
        .assert_script("Math.abs(window.scrollY - 900) <= 1", true)
        // Inertia saves the position in the history entry a moment after the scroll.
        .assert_script("history.state.documentScrollPosition.top", 900)
        .click("#entry-7 a")
        .assert_path_is("/entries/7")
        .assert_script("Math.abs(window.scrollY - 0) <= 1", true)
        .await;
}

async fn back_restores_the_scroll(app: Application, y: u32, entry: u32) {
    assert!(y > 0);
    app.visit("/")
        .execute("window.marker = 'kept'")
        .execute(&format!("window.scrollTo(0, {y})"))
        .assert_script(&format!("Math.abs(window.scrollY - {y}) <= 1"), true)
        // Inertia saves the position in the history entry a moment after the scroll.
        .assert_script("history.state.documentScrollPosition.top", y)
        .click(&format!("#entry-{entry} a"))
        .assert_path_is(&format!("/entries/{entry}"))
        .assert_script("Math.abs(window.scrollY - 0) <= 1", true)
        .back()
        .assert_path_is("/")
        .assert_script(&format!("Math.abs(window.scrollY - {y}) <= 1"), true)
        .assert_script("window.marker", "kept")
        .await;
}

cases!(back_restores_the_scroll {
    back_restores_a_short_scroll: (300, 3),
    back_restores_a_middle_scroll: (800, 6),
    back_restores_a_long_scroll: (1300, 9),
});

#[laravel::test]
async fn forward_after_back_starts_the_entry_at_the_top(app: Application) {
    app.visit("/")
        .execute("window.scrollTo(0, 700)")
        .assert_script("Math.abs(window.scrollY - 700) <= 1", true)
        // Inertia saves the position in the history entry a moment after the scroll.
        .assert_script("history.state.documentScrollPosition.top", 700)
        .click("#entry-5 a")
        .assert_path_is("/entries/5")
        .back()
        .assert_script("Math.abs(window.scrollY - 700) <= 1", true)
        .forward()
        .assert_path_is("/entries/5")
        .assert_script("Math.abs(window.scrollY - 0) <= 1", true)
        .await;
}

#[laravel::test]
async fn starring_keeps_the_scroll(app: Application) {
    let journal = app.swap(Journal::default());
    app.visit("/")
        .execute("window.marker = 'kept'")
        .execute("window.scrollTo(0, 900)")
        .assert_script("Math.abs(window.scrollY - 900) <= 1", true)
        // Inertia saves the position in the history entry a moment after the scroll.
        .assert_script("history.state.documentScrollPosition.top", 900)
        .click("#entry-7 .star")
        .assert_aria_attribute("#entry-7 .star", "pressed", "true")
        .assert_see_in("#entry-7 .star", "★")
        .assert_script("Math.abs(window.scrollY - 900) <= 1", true)
        .assert_script("window.marker", "kept")
        .await;
    assert_eq!(journal.state().starred, [7]);
}

#[laravel::test]
async fn starring_twice_unstars(app: Application) {
    let journal = app.swap(Journal::default());
    app.visit("/")
        .click("#entry-1 .star")
        .assert_aria_attribute("#entry-1 .star", "pressed", "true")
        .click("#entry-1 .star")
        .assert_aria_attribute("#entry-1 .star", "pressed", "false")
        .assert_see_in("#entry-1 .star", "☆")
        .await;
    assert!(journal.state().starred.is_empty());
}

#[laravel::test]
async fn starring_reloads_only_the_stars(app: Application) {
    app.visit("/")
        .click("Load more")
        .assert_see_in("#total", "20 shown")
        .click("#entry-15 .star")
        .assert_aria_attribute("#entry-15 .star", "pressed", "true")
        .assert_see_in("#total", "20 shown")
        .assert_count("#entries li", 20)
        .await;
}

#[laravel::test]
async fn a_visit_resets_the_sidebar_scroll(app: Application) {
    let page = app.visit("/").await;
    let top: u32 = page.script(&format!("{SCROLL_SIDEBAR_TO}(19)")).await;

    page.assert_script(&format!("Math.abs(document.getElementById('sidebar').scrollTop - {top}) <= 1"), true)
        // Inertia saves the position in the history entry a moment after the scroll.
        .assert_script("history.state.scrollRegions[0].top", top)
        .click("Bookmark 20")
        .assert_path_is("/entries/20")
        .assert_script("Math.abs(document.getElementById('sidebar').scrollTop - 0) <= 1", true)
        .await;
}

async fn back_restores_the_sidebar(app: Application, bookmark: u32) {
    let page = app.visit("/").await;
    let top: u32 = page.script(&format!("{SCROLL_SIDEBAR_TO}({})", bookmark - 1)).await;
    // Inertia saves the position in the history entry a moment after the scroll.
    page.assert_script(&format!("Math.abs(document.getElementById('sidebar').scrollTop - {top}) <= 1"), true).assert_script("history.state.scrollRegions[0].top", top).await;
    assert!(top > 0);

    page.click(&format!("Bookmark {bookmark}"))
        .assert_path_is(&format!("/entries/{bookmark}"))
        .assert_script("Math.abs(document.getElementById('sidebar').scrollTop - 0) <= 1", true)
        .back()
        .assert_path_is("/")
        .assert_script(&format!("Math.abs(document.getElementById('sidebar').scrollTop - {top}) <= 1"), true)
        .await;
}

cases!(back_restores_the_sidebar {
    back_restores_a_short_sidebar_scroll: (10),
    back_restores_a_middle_sidebar_scroll: (20),
    back_restores_a_long_sidebar_scroll: (36),
});

#[laravel::test]
async fn back_restores_both_scrolls_at_once(app: Application) {
    let page = app.visit("/").await;
    let top: u32 = page.script(&format!("{SCROLL_SIDEBAR_TO}(24)")).await;

    page.assert_script(&format!("Math.abs(document.getElementById('sidebar').scrollTop - {top}) <= 1"), true)
        // Inertia saves both positions in the history entry a moment after the scroll.
        .assert_script("history.state.scrollRegions[0].top", top)
        .execute("window.scrollTo(0, 600)")
        .assert_script("Math.abs(window.scrollY - 600) <= 1", true)
        .assert_script("history.state.documentScrollPosition.top", 600)
        .click("#entry-4 a")
        .assert_path_is("/entries/4")
        .back()
        .assert_script("Math.abs(window.scrollY - 600) <= 1", true)
        .assert_script(&format!("Math.abs(document.getElementById('sidebar').scrollTop - {top}) <= 1"), true)
        .await;
}

/// The bookmark is inside the window's viewport but below the sidebar's visible part. The click
/// scrolls the sidebar to it, as a person would, rather than clicking where the link would be,
/// outside the sidebar.
#[laravel::test]
async fn clicking_a_bookmark_below_the_sidebars_fold(app: Application) {
    app.visit("/live").click("Bookmark 12").assert_path_is("/entries/12").await;
}

async fn loads_more(app: Application, clicks: usize, shown: usize, last: usize) {
    let page = app.visit("/").execute("window.marker = 'kept'").await;
    for _ in 0..clicks {
        page.click("Load more").await;
    }

    page.assert_see_in("#total", &format!("45 entries, {shown} shown"))
        .assert_count("#entries li", shown)
        .assert_present(&format!("#entry-{last}"))
        .assert_query_string_has("page", &(clicks + 1).to_string())
        .assert_script("window.marker", "kept")
        .await;
    if shown < 45 { page.assert_present("#more").await } else { page.assert_not_present("#more").await };
}

cases!(loads_more {
    one_load_more_shows_twenty: (1, 20, 20),
    two_load_mores_show_thirty: (2, 30, 30),
    three_load_mores_show_forty: (3, 40, 40),
    four_load_mores_show_all_forty_five: (4, 45, 45),
});

#[laravel::test]
async fn back_keeps_the_loaded_entries_and_the_scroll(app: Application) {
    app.visit("/")
        .click("Load more")
        .assert_see_in("#total", "20 shown")
        .execute("window.scrollTo(0, 3000)")
        .assert_script("Math.abs(window.scrollY - 3000) <= 1", true)
        // Inertia saves the position in the history entry a moment after the scroll.
        .assert_script("history.state.documentScrollPosition.top", 3000)
        .click("#entry-16 a")
        .assert_path_is("/entries/16")
        .back()
        .assert_see_in("#total", "20 shown")
        .assert_script("Math.abs(window.scrollY - 3000) <= 1", true)
        .await;
}

#[laravel::test]
async fn a_reload_after_load_more_shows_only_the_last_page(app: Application) {
    app.visit("/")
        .click("Load more")
        .assert_see_in("#total", "20 shown")
        .refresh()
        .assert_see_in("#total", "10 shown")
        .assert_see_in("#entries li:first-child", "Entry 11")
        .await;
}

async fn opens_a_page(app: Application, page: usize, shown: usize, first: usize) {
    app.visit(&format!("/?page={page}"))
        .assert_see_in("#total", &format!("{shown} shown"))
        .assert_see_in("#entries li:first-child", &format!("Entry {first}"))
        .await;
}

cases!(opens_a_page {
    the_third_page_opens_on_its_own: (3, 10, 21),
    the_last_page_opens_with_five: (5, 5, 41),
});

#[laravel::test]
async fn the_last_page_has_no_more(app: Application) {
    app.visit("/?page=5").assert_not_present("#more").await;
}

#[laravel::test]
async fn stats_wait_until_they_scroll_into_view(app: Application) {
    app.visit("/")
        .assert_present("#stats-loading")
        .assert_not_present("#stats")
        // `WhenVisible` reloads from its observer's callback. An observer created later gets its first
    // callback after it, so by then a reload would have started...
        .execute("new IntersectionObserver(() => { window.observed = true; }).observe(document.getElementById('stats-loading'))")
        .assert_script("window.observed", true)
        .assert_script("window.inertiaRequests", 0)
        .execute("document.getElementById('stats-loading').scrollIntoView()")
        .assert_see_in("#stats", "0 starred of 45")
        .assert_not_present("#stats-loading")
        .await;
}

#[laravel::test]
async fn stats_count_the_stars(app: Application) {
    let journal = app.swap(Journal::default());
    journal.state().starred = vec![1, 2, 3];
    app.visit("/")
        .execute("document.getElementById('stats-loading').scrollIntoView()")
        .assert_see_in("#stats", "3 starred of 45")
        .await;
}

#[laravel::test]
async fn stats_load_after_scrolling_past_loaded_entries(app: Application) {
    app.visit("/")
        .click("Load more")
        .assert_see_in("#total", "20 shown")
        .execute("window.scrollTo(0, document.body.scrollHeight)")
        .assert_see_in("#stats", "of 45")
        .await;
}
