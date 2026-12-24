//! Assertions inside an element: several matches, hidden parts, and elements that hold nothing.

use crate::support::*;

#[laravel::test]
async fn text_in_any_of_several_elements_is_seen_in_them(app: Application) {
    app.visit(UPGRADING)
        .assert_count(".step", 3)
        .assert_see_in(".step", "Export")
        .assert_see_in(".step", "Upgrade")
        .assert_dont_see_in(".step", "Publish")
        // No single step holds both words.
        .assert_dont_see_in(".step", "Export Upgrade")
        .assert_dont_see_in(".step", "ExportUpgrade")
        .assert_see_in("#done", "ExportUpgrade")
        .await;
}

/// Nothing asserts that an element doesn't show a text it holds hidden, so a test checks that the
/// hidden part is missing, and that the whole page doesn't show the text.
#[laravel::test]
async fn hidden_text_is_neither_seen_in_its_element_nor_missing_from_it(app: Application) {
    app.visit(UPGRADING)
        .assert_present("#warnings p")
        .assert_missing("#warnings p")
        .assert_dont_see("The upgrade failed.")
        .assert_missing(".step[hidden]")
        .assert_dont_see("Roll back")
        .await;
}

#[laravel::test]
#[should_panic(expected = "expected not to see `Roll back` in `.step`, but it's there")]
async fn assert_dont_see_in_counts_text_that_is_hidden(app: Application) {
    app.visit(UPGRADING)
        .assert_dont_see("Roll back")
        .assert_dont_see_in(".step", "Roll back")
        .await;
}

#[laravel::test]
async fn whitespace_a_comment_or_an_empty_child_is_nothing(app: Application) {
    app.visit(UPGRADING)
        .assert_source_in_has("#notes", "<!-- No notes yet. -->")
        .assert_see_nothing_in("#notes")
        .assert_see_nothing_in("#pending")
        // A no-break space and a zero-width space.
        .assert_script("document.getElementById('blank').textContent", "\u{a0}\u{200b} ")
        .assert_see_nothing_in("#blank")
        .assert_see_anything_in("#backup")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: assert_see_nothing_in counts hidden text and the source of a script; see README"]
async fn an_element_that_shows_nothing_holds_nothing_to_see(app: Application) {
    app.visit(UPGRADING)
        .assert_missing("#warnings p")
        .assert_see_nothing_in("#warnings")
        .assert_see_nothing_in("#summary-data")
        .await;
}

#[laravel::test]
async fn the_first_match_decides_and_generated_text_doesnt_count(app: Application) {
    app.visit(UPGRADING)
        // The first block after the heading is empty, and the ones after it aren't.
        .assert_see_nothing_in("#after ~ div")
        // The first paragraph after this heading has text, and a later one has none.
        .assert_see_anything_in("#before ~ p")
        .assert_see_anything_in(".step")
        // The reader sees "Tip:", which the style sheet adds.
        .assert_script(
            "getComputedStyle(document.getElementById('tip-only'), '::before').content",
            "\"Tip: \"",
        )
        .assert_visible("#tip-only")
        .assert_see_nothing_in("#tip-only")
        .await;
}
