//! What a reader does: search, follow a result, switch version, read a footnote, copy an example.

use crate::support::*;

#[laravel::test]
async fn a_search_marks_what_it_found_and_leads_to_the_article(app: Application) {
    app.visit(HOME)
        .fill("Search the docs", "TARTED")
        .press("Search")
        .assert_path_is("/search")
        .assert_query_string_has("q", "TARTED")
        .assert_title("Search: TARTED — Lantern Docs")
        .assert_see_in("#summary", "1 result for “TARTED” in v2.1")
        .assert_count(".result", 1)
        // The marks split the word, which still reads as one.
        .assert_source_in_has(
            "@result-install",
            "<a href=\"/docs/2.1/install\">Getting s<mark>tarted</mark></a>",
        )
        .assert_see_in("@result-install", "Getting started")
        .assert_see_in("#results mark", "tarted")
        .click("[data-test=result-install] a")
        .assert_path_is("/docs/2.1/install")
        .assert_see_in(":is(h1)", "Getting started")
        .await;
}

#[laravel::test]
async fn a_search_reads_the_words_of_an_article_and_not_its_markup(app: Application) {
    app.visit("/search?version=2.1&q=rollout")
        .assert_see_in("#summary", "5 results for “rollout” in v2.1")
        // The article breaks this name with zero-width spaces, which the search leaves out.
        .assert_see_in("@result-writing", "lantern_rollout_percentage")
        .assert_source_in_has("@result-writing", "lantern_<mark>rollout</mark>_percentage")
        .assert_see_in("@result-dashboards", "Dashboards & reports")
        .assert_source_in_has("@result-dashboards", "Dashboards &amp; reports")
        // The script that draws the chart isn't something to find.
        .navigate("/search?version=2.1&q=fillStyle")
        .assert_see_in("#summary", "No results for “fillStyle” in v2.1.")
        .assert_see_nothing_in("#results")
        .await;
}

#[laravel::test]
async fn a_search_for_markup_shows_it_as_text(app: Application) {
    app.visit(HOME)
        .fill("q", "<mark>x</mark> & \"y\"")
        .press("Search")
        .assert_see_in("#summary", "No results for “<mark>x</mark> & \"y\"” in v2.1.")
        .assert_value("q", "<mark>x</mark> & \"y\"")
        .assert_source_in_has("#summary", "“&lt;mark&gt;x&lt;/mark&gt; &amp; \"y\"”")
        .assert_source_in_has("#search", "value=\"&lt;mark&gt;x&lt;/mark&gt; &amp; &quot;y&quot;\"")
        .assert_not_present("#content mark")
        .await;
}

#[laravel::test]
async fn switching_version_keeps_the_article_and_the_search(app: Application) {
    app.visit(INSTALL)
        .assert_see_in("#requirement-list", "Node 20 or newer")
        .assert_selected("docs_version", "2.1")
        .select("docs_version", "1.4")
        .assert_path_is("/docs/1.4/install")
        .assert_selected("docs_version", "1.4")
        .assert_see_in("#requirement-list", "Node 16 or newer")
        .assert_see_in("#meta", "Applies to v1.4 Old release")
        .assert_dont_see("Glossary")
        .fill("q", "set up")
        .press("Search")
        .assert_query_string_has("version", "1.4")
        .assert_see_in("#summary", "1 result for “set up” in v1.4")
        .assert_attribute("[data-test=result-install] a", "href", "/docs/1.4/install")
        .await;
}

#[laravel::test]
async fn switching_to_a_version_without_the_article_says_so(app: Application) {
    app.visit(GLOSSARY)
        // The label of the select, and the label of its option.
        .select("Version", "v1.4")
        .assert_path_is("/docs/1.4")
        .assert_see_in("#notice", "The v1.4 docs have no page called “Glossary”.")
        .assert_see_in(":is(h1)", "Lantern 1.4 documentation")
        .refresh()
        .assert_not_present("#notice")
        .await;
}

#[laravel::test]
async fn a_footnote_leads_to_its_note_and_back(app: Application) {
    app.visit(INSTALL)
        .click("@footnote-node")
        .assert_fragment_is("fn-node")
        .assert_see_in(":target", "Node 18 works until April 2027.")
        .click("@back-node")
        .assert_fragment_is("fnref-node")
        .assert_see_in(":target", "2")
        .back()
        .assert_fragment_is("fn-node")
        .back()
        .assert_fragment_is("")
        .click("@footnote-latency")
        .assert_see_in(":target", "The median check takes 40 µs on a 2024 laptop.")
        .await;
}

#[laravel::test]
async fn copying_an_example_swaps_the_label_of_its_button(app: Application) {
    let page = app
        .visit(INSTALL)
        .assert_see_in("@copy-config", "Copy")
        .assert_dont_see("Copied!")
        .press("Copy")
        .assert_see_in("@copy-config", "Copied!")
        .assert_missing(".copy .idle")
        .assert_script("getComputedStyle(document.getElementById('toast')).opacity", "1")
        .assert_see_in("#toast", "Copied to clipboard")
        .await;

    let copied: String = page.script("window.copied").await;
    assert_eq!(copied, page.text("#config-code").await);
    assert!(copied.contains("name\t= \"checkout\"\nkey\t"), "{copied:?}");
}

#[laravel::test]
async fn a_term_explains_itself_under_the_pointer_and_with_the_focus(app: Application) {
    let tooltip = "[data-test=tip-segment] [role=tooltip]";

    app.visit(GLOSSARY)
        .assert_missing(tooltip)
        .assert_see_in(
            "#intro",
            "A segment gets a flag by its rollout, and a kill switch stops it.",
        )
        .hover("@tip-segment")
        .assert_see_in(tooltip, "A group of users who share a trait.")
        .hover(":is(h1)")
        .assert_missing(tooltip)
        .keys("@tip-segment", "Shift")
        .assert_focused("@tip-segment")
        .assert_visible(tooltip)
        // A definition in a popover, which the Escape key closes.
        .assert_missing("#definition")
        .click("@open-definition")
        .assert_see_in("#definition", "A flag that turns a feature off for everyone at once.")
        .keys(":focus", "Escape")
        .assert_missing("#definition")
        // This hint is generated text, so only a script can read it.
        .hover("@hint-rollout")
        .assert_script(
            "getComputedStyle(document.querySelector('.hint'), '::after').content",
            "\" (The share of users who get a flag.)\"",
        )
        .assert_dont_see_in("#intro", "(The share of users who get a flag.)")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: a click lands where its element was before the pointer left a hint that had pushed it aside; see README"]
async fn a_click_follows_a_button_that_moves_when_the_pointer_leaves_a_hint(app: Application) {
    app.visit(GLOSSARY)
        .hover("@hint-rollout")
        .click("@open-definition")
        .assert_visible("#definition")
        .await;
}
