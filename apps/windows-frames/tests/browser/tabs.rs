//! Links that open a new tab. A click that opens one moves the test into it, and the test can't
//! return to the first tab.

use crate::support::*;

async fn opens(app: Application, link: &str, path: &str, title: &str) {
    app.visit("/")
        .await
        .click(link)
        .assert_path_is(path)
        .assert_title(title)
        .assert_dont_see("This is the home tab.")
        .await;
}

cases!(opens {
    a_blank_target_opens_article_one: ("#new-tab", "/articles/1", "Article 1"),
    a_blank_target_without_an_opener_opens_article_two: ("#new-tab-noopener", "/articles/2", "Article 2"),
    a_named_target_opens_article_three: ("#named-target", "/articles/3", "Article 3"),
    a_plain_link_opens_article_four_here: ("#same-tab", "/articles/4", "Article 4"),
});

async fn opener(app: Application, link: &str, text: &str) {
    app.visit("/").await.click(link).assert_see_in("#opener", text).await;
}

cases!(opener {
    a_blank_target_gets_no_opener: ("#new-tab", "No opener."),
    rel_noopener_gets_no_opener: ("#new-tab-noopener", "No opener."),
    a_named_target_keeps_its_opener: ("#named-target", "Opened by another page."),
    a_plain_link_has_no_opener: ("#same-tab", "No opener."),
});

async fn referrer(app: Application, link: &str, text: &str) {
    app.visit("/").await.click(link).assert_see_in("#referrer", text).await;
}

cases!(referrer {
    a_blank_target_sends_the_referrer: ("#new-tab", "Referred by /"),
    rel_noreferrer_sends_none: ("#new-tab-noopener", "No referrer."),
    a_named_target_sends_the_referrer: ("#named-target", "Referred by /"),
    a_plain_link_sends_the_referrer: ("#same-tab", "Referred by /"),
});

async fn window_name(app: Application, link: &str, text: &str) {
    app.visit("/").await.click(link).assert_see_in("#window-name", text).await;
}

cases!(window_name {
    a_named_target_names_the_window: ("#named-target", "Window: reader"),
    a_blank_target_leaves_it_unnamed: ("#new-tab", "Unnamed window."),
});

#[laravel::test]
async fn a_new_tab_starts_its_own_history(app: Application) {
    app.visit("/")
        .await
        .click("#new-tab")
        .assert_script("history.length", 1)
        .back()
        .assert_path_is("/articles/1")
        .await;
}

#[laravel::test]
async fn a_plain_link_keeps_the_history(app: Application) {
    app.visit("/")
        .await
        .click("#same-tab")
        .assert_script("history.length", 3)
        .back()
        .assert_path_is("/")
        .assert_see("This is the home tab.")
        .await;
}

#[laravel::test]
async fn the_new_tab_can_navigate_on(app: Application) {
    app.visit("/")
        .await
        .click("#new-tab")
        .click("Back to the reading room")
        .assert_path_is("/")
        .assert_see("This is the home tab.")
        .back()
        .assert_path_is("/articles/1")
        .await;
}

#[laravel::test]
async fn a_named_window_is_reused(app: Application) {
    app.visit("/")
        .await
        .click("#named-target")
        .navigate("/")
        .click("#named-target")
        .assert_path_is("/articles/3")
        .assert_script("history.length", 3)
        .await;
}

#[laravel::test]
async fn the_new_tab_shares_the_session(app: Application) {
    app.visit("/visits")
        .await
        .assert_see("Visits in this session: 1")
        .navigate("/")
        .click("#visits-tab")
        .assert_see("Visits in this session: 2")
        .await;
}

#[laravel::test]
async fn the_new_tab_shares_cookies_and_storage(app: Application) {
    let page = app.visit("/").await;
    page.script("() => { document.cookie = 'theme=dark; path=/'; localStorage.setItem('draft', 'kept'); }").await;
    page.click("#new-tab")
        .assert_script("document.cookie.includes('theme=dark')", true)
        .assert_script("localStorage.getItem('draft')", "kept")
        .await;
}

/// `history.length` counts the blank page that each test's tab starts on.
#[laravel::test]
async fn the_next_test_starts_in_one_fresh_tab(app: Application) {
    app.visit("/")
        .await
        .assert_script("history.length", 2)
        .assert_script("window.name", "")
        .assert_see("This is the home tab.")
        .await;
}

async fn link_target(app: Application, link: &str, target: Option<&str>, rel: Option<&str>) {
    let page = app.visit("/").await;

    assert_eq!(page.attribute(link, "target").await.as_deref(), target);
    assert_eq!(page.attribute(link, "rel").await.as_deref(), rel);
}

cases!(link_target {
    article_one_opens_blank: ("#new-tab", Some("_blank"), None),
    article_two_opens_blank_without_opener_or_referrer: ("#new-tab-noopener", Some("_blank"), Some("noopener noreferrer")),
    article_three_opens_in_the_reader: ("#named-target", Some("reader"), None),
    article_four_opens_here: ("#same-tab", None, None),
    the_visit_counter_opens_blank: ("#visits-tab", Some("_blank"), None),
});

#[laravel::test]
async fn refreshing_the_new_tab_keeps_it(app: Application) {
    app.visit("/")
        .await
        .click("#new-tab")
        .refresh()
        .assert_path_is("/articles/1")
        .assert_see_in("#opener", "No opener.")
        .await;
}

#[laravel::test]
async fn refreshing_the_counter_tab_counts_on(app: Application) {
    app.visit("/")
        .await
        .click("#visits-tab")
        .assert_see("Visits in this session: 1")
        .refresh()
        .assert_see("Visits in this session: 2")
        .await;
}

#[laravel::test]
async fn a_new_tab_opened_twice_moves_the_test_twice(app: Application) {
    app.visit("/")
        .await
        .click("#new-tab")
        .click("Back to the reading room")
        .click("#new-tab-noopener")
        .assert_path_is("/articles/2")
        .assert_script("history.length", 1)
        .await;
}

#[laravel::test]
async fn the_new_tab_can_open_the_frames_page(app: Application) {
    app.visit("/")
        .await
        .click("#new-tab")
        .navigate("/frames")
        .assert_see_in("#messages", "same (127.0.0.1): ready")
        .await;
}

#[laravel::test]
async fn a_new_tab_reports_no_console_noise(app: Application) {
    app.visit("/")
        .await
        .click("#new-tab")
        .assert_see("Article 1")
        .assert_no_javascript_errors()
        .assert_no_console_logs()
        .await;
}

async fn back_link(app: Application, link: &str) {
    app.visit("/")
        .await
        .click(link)
        .assert_see_link("Back to the reading room")
        .click("Back to the reading room")
        .assert_see("This is the home tab.")
        .await;
}

cases!(back_link {
    article_one_links_back: ("#new-tab"),
    article_two_links_back: ("#new-tab-noopener"),
    article_three_links_back: ("#named-target"),
});
