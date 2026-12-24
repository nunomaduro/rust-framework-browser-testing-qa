//! Text that's on the page and that the reader can't see, or can see only after a step.

use crate::support::*;

#[laravel::test]
async fn a_panel_whose_content_is_skipped_isnt_seen_until_its_tab_is_chosen(app: Application) {
    app.visit(INSTALL)
        .assert_script(
            "getComputedStyle(document.getElementById('os-linux')).contentVisibility",
            "hidden",
        )
        .assert_see_in("#os", "brew install lantern")
        .assert_dont_see("curl -fsSL")
        .assert_dont_see("winget install")
        .assert_present("#os-linux pre")
        .assert_missing("#os-linux pre")
        .click("#tab-linux")
        .assert_see_in("#os-linux", "curl -fsSL https://get.lantern.example | sh")
        .assert_dont_see("brew install lantern")
        .assert_aria_attribute("#tab-macos", "selected", "false")
        .await;
}

#[laravel::test]
async fn a_section_opens_on_a_click(app: Application) {
    app.visit(INSTALL)
        .assert_see_in("#trouble-proxy", "The CLI can't reach the API")
        .assert_dont_see("Set HTTPS_PROXY")
        // Text straight inside open details, without an element of its own.
        .assert_see_in("#trouble-key", "A key is shown once. Create a new one under Settings.")
        .assert_dont_see("Offline, Lantern serves")
        .click("The CLI can't reach the API")
        .assert_see_in("#trouble-proxy", "Set HTTPS_PROXY, then run lantern doctor.")
        .assert_source_has("<details id=\"trouble-proxy\" open=\"\">")
        .click("My key is rejected")
        .assert_dont_see("A key is shown once.")
        .assert_see_in("#trouble-key", "My key is rejected")
        .press("Advanced options")
        .assert_aria_attribute("#advanced button", "expanded", "true")
        .assert_script("document.getElementById('advanced-panel').offsetHeight > 10", true)
        .assert_see_in(
            "#advanced-panel",
            "Pass --region eu to keep evaluation data in Frankfurt.",
        )
        .await;
}

#[laravel::test]
#[ignore = "framework bug: text inside a panel of no height that hides its overflow counts as visible; see README"]
async fn text_that_an_ancestor_clips_away_isnt_seen(app: Application) {
    app.visit(INSTALL)
        .assert_script("[document.getElementById('advanced-panel').offsetHeight, getComputedStyle(document.getElementById('advanced-panel')).overflow]", (0, "hidden"))
        .assert_dont_see("Pass --region eu")
        .navigate(HOME)
        .assert_see_in("#tour", "Create a flag")
        // The second slide is outside the box of the carousel, which hides its overflow.
        .assert_dont_see("Target a segment")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: text with no opacity counts as visible; see README"]
async fn a_toast_that_has_faded_out_isnt_seen(app: Application) {
    app.visit(INSTALL)
        .assert_script("getComputedStyle(document.getElementById('toast')).opacity", "0")
        .assert_dont_see("Copied to clipboard")
        .await;
}

#[laravel::test]
async fn templates_dialogs_and_suggestions_arent_seen_until_they_are_used(app: Application) {
    app.visit(INSTALL)
        .assert_dont_see("Thanks for telling us!")
        .assert_dont_see("What should this page explain better?")
        .assert_dont_see("rollout percentage")
        .assert_present("#suggestions option")
        .press("Tell us more")
        .assert_see_in("#feedback", "What should this page explain better?")
        .press("Close")
        .assert_dont_see("What should this page explain better?")
        .press("Yes")
        .assert_see_in("#thanks", "Thanks for telling us!")
        .assert_dont_see("Was this page helpful?")
        .await;
}

#[laravel::test]
async fn text_that_is_clipped_moved_away_or_painted_over_still_counts_as_seen(app: Application) {
    app.visit(INSTALL)
        // Clipped to nothing, for screen readers only.
        .assert_script("(() => { const skip = document.querySelector('.skip'); return [skip.offsetWidth, getComputedStyle(skip).clipPath]; })()", (1, "inset(50%)"))
        .assert_see("Skip to content")
        // Far to the left of the page.
        .assert_script("document.querySelector('label[for=q]').getBoundingClientRect().right < 0", true)
        .assert_see("Search the docs")
        // The same colour as its background, until the pointer is over it.
        .assert_script("(() => { const style = getComputedStyle(document.getElementById('test-key')); return style.color === style.backgroundColor; })()", true)
        .assert_see_in("#test-key-line", "Your test key is lnt_test_81c2.")
        // A button that shows an icon, and keeps its label at no size.
        .assert_script("getComputedStyle(document.getElementById('print')).fontSize", "0px")
        .assert_see("Print this page")
        // Separators at no size are missing by themselves, and seen inside a longer text.
        .assert_missing("#crumbs .between")
        .assert_see_in("#crumbs", "Docs / v2.1 / Getting started")
        .await;
}

#[laravel::test]
async fn text_cut_off_by_an_ellipsis_or_a_line_clamp_is_seen_in_full(app: Application) {
    let cut = "(() => { const element = document.querySelector(SELECTOR); return element.scrollWidth > element.clientWidth || element.scrollHeight > element.clientHeight; })()";

    app.visit(HOME)
        .assert_script(&cut.replace("SELECTOR", "\"#site a[href$='/upgrading']\""), true)
        .assert_see_in("#site", "Upgrading to Lantern 2.1")
        .assert_script(&cut.replace("SELECTOR", "'[data-test=card-install] .summary'"), true)
        .assert_see_in("@card-install", "and an API key that can read flags.")
        .await;
}

#[laravel::test]
async fn a_visible_child_of_an_invisible_parent_is_seen(app: Application) {
    app.visit(CONTACT)
        .assert_script(
            "getComputedStyle(document.getElementById('status')).visibility",
            "hidden",
        )
        .assert_see_in("#status", "Checking the API…")
        .assert_dont_see("All systems work.")
        .assert_missing("#status")
        .assert_visible("#status .checking")
        .press("Check now")
        .assert_see_in("#status", "All systems work.")
        .assert_dont_see("Checking the API…")
        .assert_visible("#status")
        .await;
}

#[laravel::test]
async fn an_entry_without_a_box_is_seen_through_what_it_holds(app: Application) {
    app.visit(GLOSSARY)
        .assert_script("getComputedStyle(document.querySelector('[data-test=term-flag]')).display", "contents")
        .assert_visible("@term-flag")
        .assert_see_in("@term-flag", "A named switch that turns a feature on or off.")
        .assert_see_in("@term-kill-switch", "Kill switch")
        .assert_dont_see("Its meaning goes here.")
        .execute("document.querySelector('[data-test=term-flag] dd').hidden = true; document.querySelector('[data-test=term-flag] dt').hidden = true")
        .assert_missing("@term-flag")
        .assert_dont_see("A named switch")
        .await;
}

#[laravel::test]
async fn a_heading_under_the_sticky_header_is_still_seen(app: Application) {
    app.visit(INSTALL)
        .resize(1000, 400)
        .click(&contents_link("step-1"))
        .assert_fragment_is("step-1")
        .assert_script(
            "(() => { const box = document.getElementById('step-1').getBoundingClientRect(); return document.elementFromPoint(box.left + 5, box.top + box.height / 2).closest('#top') !== null; })()",
            true,
        )
        .assert_see_in("#step-1", "Step 1. Install")
        .assert_visible("#step-1")
        .await;
}

#[laravel::test]
async fn a_long_article_is_read_to_its_end(app: Application) {
    let page = app
        .visit(CHANGELOG)
        // Each release skips its rendering until it's near the window.
        .assert_script(
            "getComputedStyle(document.querySelector('.release')).contentVisibility",
            "auto",
        )
        .assert_see_in("[data-test='release-1.0.0']", "1.0.0")
        .assert_see("The first public release, on 4 March 2019.")
        .assert_source_has("<p id=\"first-release\">The first public release, on 4 March 2019.</p>")
        .assert_dont_see("The second public release")
        .assert_count(".release", 360)
        .await;

    let content = page.content().await;
    assert!(content.len() > 200_000, "the page has only {} bytes", content.len());
    assert!(content.ends_with("</body></html>"));

    // Everything the article says, as one needle.
    let text = page.text("#body").await;
    assert!(text.len() > 100_000, "the article has only {} bytes", text.len());
    page.assert_see_in("#body", &text)
        .assert_see(&text[text.len() - 20_000..])
        .await;
}
