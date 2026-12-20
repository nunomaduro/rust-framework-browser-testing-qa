//! Scroll restoration for the window and the layout's scroll region, "Load more" merging entries
//! in, and stats loaded once they scroll into view.

use crate::support::*;

#[laravel::test]
async fn a_new_page_starts_at_the_top(app: Application) {
    let page = scroll_to(app.visit("/").await, 900).await;

    page.click("#entry-7 a").assert_path_is("/entries/7").assert_scrolled(0).await;
}

async fn back_restores_the_scroll(app: Application, y: u32, entry: u32) {
    assert!(y > 0);
    let page = scroll_to(mark(app.visit("/").await).await, y).await;

    page.click(&format!("#entry-{entry} a"))
        .assert_path_is(&format!("/entries/{entry}"))
        .assert_scrolled(0)
        .back()
        .assert_path_is("/")
        .assert_scrolled(y)
        .assert_same_document()
        .await;
}

cases!(back_restores_the_scroll {
    back_restores_a_short_scroll: (300, 3),
    back_restores_a_middle_scroll: (800, 6),
    back_restores_a_long_scroll: (1300, 9),
});

#[laravel::test]
async fn forward_after_back_starts_the_entry_at_the_top(app: Application) {
    let page = scroll_to(app.visit("/").await, 700).await;

    page.click("#entry-5 a")
        .assert_path_is("/entries/5")
        .back()
        .assert_scrolled(700)
        .forward()
        .assert_path_is("/entries/5")
        .assert_scrolled(0)
        .await;
}

#[laravel::test]
async fn starring_keeps_the_scroll(app: Application) {
    let journal = journal(&app);
    let page = scroll_to(mark(app.visit("/").await).await, 900).await;

    page.click("#entry-7 .star")
        .assert_aria_attribute("#entry-7 .star", "pressed", "true")
        .assert_see_in("#entry-7 .star", "★")
        .assert_scrolled(900)
        .assert_same_document()
        .await;
    assert_eq!(journal.state().starred, [7]);
}

#[laravel::test]
async fn starring_twice_unstars(app: Application) {
    let journal = journal(&app);
    app.visit("/")
        .await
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
        .await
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
    let (page, _) = scroll_sidebar_to(app.visit("/").await, 20).await;

    page.click("Bookmark 20").assert_path_is("/entries/20").assert_sidebar_scrolled(0).await;
}

async fn back_restores_the_sidebar(app: Application, bookmark: u32) {
    let (page, top) = scroll_sidebar_to(app.visit("/").await, bookmark).await;
    assert!(top > 0);

    page.click(&format!("Bookmark {bookmark}"))
        .assert_path_is(&format!("/entries/{bookmark}"))
        .assert_sidebar_scrolled(0)
        .back()
        .assert_path_is("/")
        .assert_sidebar_scrolled(top)
        .await;
}

cases!(back_restores_the_sidebar {
    back_restores_a_short_sidebar_scroll: (10),
    back_restores_a_middle_sidebar_scroll: (20),
    back_restores_a_long_sidebar_scroll: (36),
});

#[laravel::test]
async fn back_restores_both_scrolls_at_once(app: Application) {
    let (page, top) = scroll_sidebar_to(app.visit("/").await, 25).await;
    let page = scroll_to(page, 600).await;

    page.click("#entry-4 a")
        .assert_path_is("/entries/4")
        .back()
        .assert_scrolled(600)
        .assert_sidebar_scrolled(top)
        .await;
}

/// The bookmark is inside the window's viewport but below the sidebar's visible part. The click
/// scrolls the sidebar to it, as a person would, rather than clicking where the link would be,
/// outside the sidebar.
#[laravel::test]
async fn clicking_a_bookmark_below_the_sidebars_fold(app: Application) {
    app.visit("/live").await.click("Bookmark 12").assert_path_is("/entries/12").await;
}

async fn loads_more(app: Application, clicks: usize, shown: usize, last: usize) {
    let mut page = mark(app.visit("/").await).await;
    for _ in 0..clicks {
        page = page.click("Load more").await;
    }

    let page = page
        .assert_see_in("#total", &format!("45 entries, {shown} shown"))
        .assert_count("#entries li", shown)
        .assert_present(&format!("#entry-{last}"))
        .assert_query_string_has("page", &(clicks + 1).to_string())
        .assert_same_document()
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
    let page = app.visit("/").await.click("Load more").assert_see_in("#total", "20 shown").await;
    let page = scroll_to(page, 3000).await;

    page.click("#entry-16 a")
        .assert_path_is("/entries/16")
        .back()
        .assert_see_in("#total", "20 shown")
        .assert_scrolled(3000)
        .await;
}

#[laravel::test]
async fn a_reload_after_load_more_shows_only_the_last_page(app: Application) {
    app.visit("/")
        .await
        .click("Load more")
        .assert_see_in("#total", "20 shown")
        .refresh()
        .assert_see_in("#total", "10 shown")
        .assert_see_in("#entries li:first-child", "Entry 11")
        .await;
}

async fn opens_a_page(app: Application, page: usize, shown: usize, first: usize) {
    app.visit(&format!("/?page={page}"))
        .await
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
    app.visit("/?page=5").await.assert_not_present("#more").await;
}

#[laravel::test]
async fn stats_wait_until_they_scroll_into_view(app: Application) {
    let page = app.visit("/").await.assert_present("#stats-loading").assert_not_present("#stats").await;
    // `WhenVisible` reloads from its observer's callback. An observer created later gets its first
    // callback after it, so by then a reload would have started...
    page.script("new IntersectionObserver(() => { window.observed = true; }).observe(document.getElementById('stats-loading'))").await;
    let page = page.assert_script("window.observed", true).assert_script("window.inertiaRequests", 0).await;
    page.script("document.getElementById('stats-loading').scrollIntoView()").await;

    page.assert_see_in("#stats", "0 starred of 45").assert_not_present("#stats-loading").await;
}

#[laravel::test]
async fn stats_count_the_stars(app: Application) {
    let journal = journal(&app);
    journal.state().starred = vec![1, 2, 3];
    let page = app.visit("/").await;
    page.script("document.getElementById('stats-loading').scrollIntoView()").await;

    page.assert_see_in("#stats", "3 starred of 45").await;
}

#[laravel::test]
async fn stats_load_after_scrolling_past_loaded_entries(app: Application) {
    let page = app.visit("/").await.click("Load more").assert_see_in("#total", "20 shown").await;
    page.script("window.scrollTo(0, document.body.scrollHeight)").await;

    page.assert_see_in("#stats", "of 45").await;
}
