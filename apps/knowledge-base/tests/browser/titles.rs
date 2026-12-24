//! The title of the page, which is compared exactly.

use crate::support::*;

#[laravel::test]
async fn a_title_loses_the_whitespace_around_and_inside_it(app: Application) {
    app.visit(HOME)
        .assert_source_has("<title>\n        Lantern Docs v2.1\n    </title>")
        .assert_title("Lantern Docs v2.1")
        .navigate("/search?version=2.1&q=kill%20%20%20switch")
        .assert_value("q", "kill   switch")
        .assert_title("Search: kill switch — Lantern Docs")
        .assert_title_contains("kill switch")
        .await;
}

#[laravel::test]
async fn a_title_shows_its_entities_and_emoji_as_characters(app: Application) {
    app.visit(CONTACT)
        .assert_title("Support & contact — Lantern Docs")
        .assert_title_contains("& contact")
        .assert_source_has("<title>Support &amp; contact — Lantern Docs</title>")
        .navigate(WHATS_NEW)
        .assert_title("What's new? 🎉 — Lantern Docs")
        .assert_title_contains("? 🎉 —")
        .navigate("/search?q=%3Cb%3E")
        .assert_title("Search: <b> — Lantern Docs")
        .assert_source_has("Search: &lt;b&gt; — Lantern Docs")
        .await;
}

/// The heading of this page says "Lantern 2.1" with a no-break space, and so does its title.
#[laravel::test]
async fn a_no_break_space_in_a_title_matches_only_itself(app: Application) {
    app.visit(UPGRADING)
        .assert_see_in(":is(h1)", "Upgrading to Lantern 2.1")
        .assert_title("Upgrading to Lantern\u{a0}2.1 — Lantern Docs")
        .assert_title_contains("Lantern\u{a0}2.1")
        .assert_title_contains("Lantern Docs")
        .assert_title_contains("")
        .await;
}

#[laravel::test]
#[should_panic(
    expected = "expected the page title to be `Upgrading to Lantern 2.1 — Lantern Docs`, but it's `Upgrading to Lantern\u{a0}2.1 — Lantern Docs`"
)]
async fn assert_title_takes_a_plain_space_for_another_character(app: Application) {
    app.visit(UPGRADING)
        .assert_title("Upgrading to Lantern 2.1 — Lantern Docs")
        .await;
}

#[laravel::test]
async fn a_title_follows_the_section_that_the_reader_jumps_to(app: Application) {
    app.visit(INSTALL)
        .assert_title("Getting started — Lantern Docs")
        .click(&contents_link("step-1"))
        .assert_title("Step 1. Install · Getting started — Lantern Docs")
        .assert_title_contains("Step 1.")
        .click("@footnote-node")
        .assert_title("Getting started — Lantern Docs")
        .back()
        .assert_title("Step 1. Install · Getting started — Lantern Docs")
        .await;
}

#[laravel::test]
async fn a_page_without_a_title_has_an_empty_one_whatever_its_drawing_is_called(app: Application) {
    app.visit("/embed/rollout")
        .assert_source_has("<title>Rollout sparkline</title>")
        .assert_dont_see("Rollout sparkline")
        .assert_title("")
        .assert_title_contains("")
        .navigate(DASHBOARDS)
        .assert_source_in_has("#throughput", "<title>Throughput at the launch</title>")
        .assert_title("Dashboards & reports — Lantern Docs")
        .await;
}
