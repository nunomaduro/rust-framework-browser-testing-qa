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

/// `AGENTS.md` item 6. The assertion that the link is missing passes while the link is there.
#[laravel::test]
async fn a_label_that_is_also_a_selector_isnt_found_as_a_link(app: Application) {
    for (label, section) in [("#hashtag", "tags"), ("example.com", "domains")] {
        let link = contents_link(section);

        app.visit(WHATS_NEW)
            .assert_visible(&link)
            .assert_see_in(&link, label)
            .assert_see(label)
            .assert_dont_see_link(label)
            .assert_count(label, 0)
            .click(&link)
            .assert_fragment_is(section)
            .await;
    }
}

#[laravel::test]
#[should_panic(expected = "`FAQ (new)` isn't a valid CSS selector")]
async fn a_label_with_brackets_isnt_a_valid_selector(app: Application) {
    app.visit(WHATS_NEW)
        .assert_see_in(&contents_link("faq"), "FAQ (new)")
        .press("FAQ (new)")
        .await;
}

#[laravel::test]
#[should_panic(expected = "`C++ SDK` isn't a valid CSS selector")]
async fn a_label_with_plus_signs_isnt_a_valid_selector(app: Application) {
    app.visit(WHATS_NEW)
        .assert_see_in(&contents_link("cpp-sdk"), "C++ SDK")
        .assert_see_link("C++ SDK")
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
        .assert_see_link(&site_link("install"))
        .assert_dont_see_link(&site_link("faq"))
        .await;
}

#[laravel::test]
#[ignore = "framework bug: a link or button that holds hidden text isn't found by the text it shows; see README"]
async fn a_link_with_a_hidden_badge_is_found_by_the_text_it_shows(app: Application) {
    app.visit(INSTALL)
        .assert_missing("#site .badge")
        .assert_see_in(&site_link("glossary"), "Glossary")
        .assert_see_link("Glossary")
        .click("Glossary")
        .assert_path_is("/docs/2.1/glossary")
        .await;
}
