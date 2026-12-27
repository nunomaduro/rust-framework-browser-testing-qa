//! Finding the links of a table of contents by their labels, as the product team wrote them.

use app::content::HIGHLIGHTS;

use crate::support::*;

/// The labels with nothing that CSS uses, which find their links as text.
const AS_TEXT: [&str; 5] = ["50% faster", "a/b testing", "Q&A", "What's next?", "Step 1. Upgrade"];

fn section_of(label: &str) -> &'static str {
    HIGHLIGHTS
        .iter()
        .find(|(_, heading, _)| *heading == label)
        .expect("the label is a heading")
        .0
}

#[laravel::test]
async fn a_label_without_css_punctuation_finds_its_link(app: Application) {
    for label in AS_TEXT {
        app.visit(WHATS_NEW)
            .assert_see_link(label)
            .press(label)
            .assert_fragment_is(section_of(label))
            .assert_title(&format!("{label} · What's new? 🎉 — Lantern Docs"))
            .await;
    }
}

/// A heading and its link in the table of contents say the same, and the heading comes first.
#[laravel::test]
async fn a_click_on_a_label_takes_the_heading_and_a_press_takes_the_first_link(app: Application) {
    app.visit(WHATS_NEW)
        .assert_count("50% faster", 2)
        .click("50% faster")
        .assert_fragment_is("")
        .press("50% faster")
        .assert_fragment_is("faster")
        // `v2.1` is also a breadcrumb, an option of the version select, a heading, and a link to it.
        .assert_count("v2.1", 4)
        .assert_see_link("v2.1")
        .press("v2.1")
        .assert_path_is("/docs/2.1")
        .await;
}

/// A label that starts with `#` is always CSS, so the assertion that its link is missing passes while the
/// link is there. A label such as `example.com` is CSS only when an element matches it.
#[laravel::test]
async fn only_a_label_that_starts_like_a_selector_isnt_found_as_a_link(app: Application) {
    app.visit(WHATS_NEW)
        .assert_visible(&"#toc a[href='#tags']")
        .assert_see_in(&"#toc a[href='#tags']", "#hashtag")
        .assert_see("#hashtag")
        .assert_dont_see_link("#hashtag")
        .assert_count("#hashtag", 0)
        .click(&"#toc a[href='#tags']")
        .assert_fragment_is("tags")
        .assert_see_link("example.com")
        .press("example.com")
        .assert_fragment_is("domains")
        .await;
}

#[laravel::test]
async fn a_label_with_brackets_finds_its_link(app: Application) {
    app.visit(WHATS_NEW)
        .assert_see_in("#toc a[href='#faq']", "FAQ (new)")
        .press("FAQ (new)")
        .assert_fragment_is("faq")
        .await;
}

#[laravel::test]
async fn a_label_with_plus_signs_finds_its_link(app: Application) {
    app.visit(WHATS_NEW)
        .assert_see_in("#toc a[href='#cpp-sdk']", "C++ SDK")
        .assert_see_link("C++ SDK")
        .press("C++ SDK")
        .assert_fragment_is("cpp-sdk")
        .await;
}

#[laravel::test]
async fn a_link_is_found_only_by_its_whole_text_in_its_own_case(app: Application) {
    app.visit(INSTALL)
        .assert_see_link("Getting started")
        .assert_see("getting started")
        .assert_dont_see_link("getting started")
        .assert_dont_see_link("Getting")
        .assert_see_link("Step 1. Install")
        .assert_dont_see_link("Step 1.")
        // A link by its selector, whatever its text.
        .assert_see_link("#site a[href='/docs/2.1/install']")
        .assert_dont_see_link("#site a[href='/docs/2.1/faq']")
        .await;
}

#[laravel::test]
async fn a_link_with_a_hidden_badge_is_found_by_the_text_it_shows(app: Application) {
    app.visit(INSTALL)
        .assert_missing("#site .badge")
        .assert_see_in("#site a[href='/docs/2.1/glossary']", "Glossary")
        .assert_see_link("Glossary")
        .click("Glossary")
        .assert_path_is("/docs/2.1/glossary")
        .await;
}
