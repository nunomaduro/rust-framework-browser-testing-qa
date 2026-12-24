//! Where one piece of text ends and the next begins: line breaks, blocks, cells, and the
//! whitespace of the needle itself.

use crate::support::*;

#[laravel::test]
async fn a_formatted_address_reads_as_its_lines_in_a_row(app: Application) {
    app.visit(CONTACT)
        .assert_see_in(
            "#hq",
            "Lantern Labs, Inc. 548 Market Street, Suite 21 San Francisco, CA 94104",
        )
        .assert_see_in(
            "#hq",
            "Lantern Labs, Inc.\n548 Market Street, Suite 21\nSan Francisco, CA 94104",
        )
        .assert_see_in("#hq", "  \t548 Market   Street,\r\n Suite 21 \n")
        .assert_dont_see_in("#hq", "Inc.548")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: text on both sides of a <br> reads as one word; see README"]
async fn a_line_break_separates_the_lines_of_a_minified_address(app: Application) {
    app.visit(CONTACT)
        .assert_see_in("#eu", "Lantern Labs GmbH Torstraße 49 10119 Berlin")
        .assert_dont_see("GmbHTorstraße")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: the text of cells, list items, and blocks reads as one word; see README"]
async fn minified_cells_items_and_blocks_are_separate_words(app: Application) {
    app.visit(CONTACT)
        .assert_see_in("@person-ada", "Ada Okafor Support lead ada@lantern.example")
        .assert_see_in("#team", "Name Role Email")
        .assert_see_in("#opening", "Monday to Friday 09:00 to 18:00 CET")
        .assert_see_in("#sla", "First answer 4 hours")
        .await;
}

#[laravel::test]
async fn text_runs_on_from_a_heading_into_its_paragraphs(app: Application) {
    app.visit(UPGRADING)
        .assert_see("Before you start Export your flags first.")
        .assert_see("The export keeps every rule. The upgrade takes about a minute. Afterwards")
        .await;
}

#[laravel::test]
async fn a_code_block_reads_as_words_and_keeps_its_layout_as_text(app: Application) {
    let page = app
        .visit(INSTALL)
        .assert_see_in("#config-code", "[project] name = \"checkout\" key = \"lnt_live_4f9a\" [flags]")
        .assert_see_in("#config-code", "[project]\nname\t= \"checkout\"\nkey\t= \"lnt_live_4f9a\"\n\n[flags]")
        .assert_dont_see_in("#config-code", "[project]name")
        // The last line is below the fold of the block, which scrolls.
        .assert_script("(() => { const code = document.getElementById('config-code'); return code.scrollHeight > code.clientHeight + 20; })()", true)
        .assert_see_in("#config-code", "# end of lantern.toml")
        .await;

    let code = page.text("#config-code").await;
    assert!(
        code.starts_with("[project]\nname\t= \"checkout\"\nkey\t= \"lnt_live_4f9a\"\n\n[flags]\n"),
        "{code:?}"
    );
    assert!(code.ends_with("level\t= \"warn\"\n# end of lantern.toml"), "{code:?}");
}

#[laravel::test]
async fn inline_elements_dont_split_the_words_they_style(app: Application) {
    app.visit(WRITING)
        .assert_see_in("#emphasis", "A kill switch turns a feature off for everyone.")
        .assert_see_in("#edit", "A flag is toggled turned on for each environment.")
        .assert_see_in("#address", "https://api.lantern.example/v2/flags")
        .assert_see_in("#abbreviation", "within the SLA.")
        .navigate(INSTALL)
        // A footnote's number sits on the word before it, so it's part of the sentence.
        .assert_see("network.1 This guide takes about five minutes.")
        .assert_dont_see("network. This guide")
        .assert_see_in("#requirement-list", "Node 20 or newer2")
        .await;
}

#[laravel::test]
async fn an_empty_or_blank_needle_is_seen_on_any_page(app: Application) {
    app.visit(UPGRADING)
        .assert_see("")
        .assert_see(" \n\t ")
        .assert_see_in("#backup", "")
        .await;
}
