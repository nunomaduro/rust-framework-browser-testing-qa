//! Characters that look alike, or don't show at all: spaces, hyphens, quotes, accents, case, and
//! emoji.

use crate::support::*;

#[laravel::test]
async fn every_kind_of_space_matches_a_plain_one(app: Application) {
    app.visit(WRITING)
        .assert_see_in("#units", "40 µs with a no-break space")
        .assert_see_in("#units", "10 000 flags with a thin space")
        .assert_see_in("#units", "§ 4 with a narrow one")
        .assert_see_in("#units", "40\u{a0}µs")
        .assert_see_in("#spacing", "Between words, one space is enough.")
        .assert_see_in("#spacing", "Between\u{2003}words,\u{a0}\u{a0}one")
        .assert_dont_see_in("#units", "10000")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: a soft hyphen, a zero-width space or non-joiner, or a direction mark splits the word around it; see README"]
async fn characters_that_show_nothing_dont_split_a_word(app: Application) {
    app.visit(WRITING)
        .assert_see_in("#hyphens", "as in evaluation and percentage.")
        .assert_see_in("#joiner", "shelfful")
        .assert_see_in("#identifier", "lantern_rollout_percentage")
        .assert_dont_see("lantern_ rollout_ percentage")
        .navigate(LOCALIZATION)
        .assert_see_in("#hebrew", "C++ SDK")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: a letter followed by a combining accent isn't found as the accented letter; see README"]
async fn a_decomposed_accent_reads_as_its_letter(app: Application) {
    app.visit(LOCALIZATION)
        .assert_see_in("#composed", "Café Zoë")
        .assert_see_in("#decomposed", "Café Noël")
        .await;
}

#[laravel::test]
async fn curly_quotes_arent_straight_ones(app: Application) {
    app.visit(WRITING)
        .assert_see_in("#curly", "Write “on” and “off”, and don’t write them")
        .assert_dont_see_in("#curly", "\"on\"")
        .assert_dont_see_in("#curly", "don't")
        .await;
}

#[laravel::test]
async fn text_is_found_in_any_case_but_a_dotted_capital_i_isnt_a_plain_i(app: Application) {
    app.visit(LOCALIZATION)
        .assert_see_in("#composed", "CAFÉ ZOË")
        .assert_see_in("#german", "große straße")
        .assert_see_in("#greek", "κοσμος and ΟΔΌΣ")
        // The page says "İstanbul", whose lower case is an "i" and a combining dot.
        .assert_see_in("#turkish", "İSTANBUL")
        .assert_dont_see_in("#turkish", "istanbul")
        .assert_dont_see_in("#turkish", "ISTANBUL")
        .navigate(WRITING)
        // The style sheet shows the label in capitals, and the page holds it in lower case.
        .assert_script(
            "getComputedStyle(document.getElementById('label')).textTransform",
            "uppercase",
        )
        .assert_see_in("#label", "DEPRECATED")
        .assert_see_in("#label", "deprecated")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: a needle that ends in a capital sigma isn't found inside a longer word; see README"]
async fn a_part_of_a_greek_word_in_capitals_is_found(app: Application) {
    app.visit(LOCALIZATION)
        .assert_see_in("#greek", "ΚΟΣΜ")
        .assert_see_in("#greek", "ΚΟΣ")
        .await;
}

#[laravel::test]
#[ignore = "framework bug: text isn't found by the letters it shows when a letter capitalises to two, or is a ligature; see README"]
async fn text_is_found_by_the_letters_it_shows(app: Application) {
    app.visit(LOCALIZATION)
        .assert_script(
            "getComputedStyle(document.getElementById('caps')).textTransform",
            "uppercase",
        )
        .assert_see_in("#caps", "GROSSE STRASSE")
        .navigate(WRITING)
        .assert_see_in("#ligature", "final flag")
        .await;
}

#[laravel::test]
async fn an_emoji_is_found_whole_and_by_any_part_of_its_sequence(app: Application) {
    app.visit(LOCALIZATION)
        .assert_see_in("#reactions", "👍🏽 ❤️ 👨‍👩‍👧 🇵🇹")
        // Parts of a sequence, which a reader never sees by themselves.
        .assert_see_in("#reactions", "👍")
        .assert_see_in("#reactions", "👩")
        .assert_see_in("#reactions", "\u{2764}")
        .assert_dont_see_in("#reactions", "🇹🇵")
        // The heart drawn as text holds another selector than the one drawn as an emoji.
        .assert_see_in("#plain-heart", "\u{2764}")
        .assert_dont_see_in("#plain-heart", "\u{2764}\u{fe0f}")
        .await;
}

#[laravel::test]
async fn text_is_compared_in_the_order_of_the_document_not_as_it_reads(app: Application) {
    app.visit(LOCALIZATION)
        .assert_see_in("#arabic", "مرحبا بالعالم")
        // The browser draws this name from right to left, as "nretnaL".
        .assert_see_in("#mirrored", "right to left: Lantern")
        .assert_dont_see_in("#mirrored", "nretnaL")
        .navigate(WRITING)
        // An annotation follows its base, and the brackets for browsers without ruby are hidden.
        .assert_see_in("#reading", "機能きのう means feature")
        .assert_dont_see("機能(きのう)")
        // A reader sees 東京 with its reading above, but each reading sits between the two.
        .assert_see_in("#tokyo", "東とう京きょう")
        .assert_dont_see("東京")
        .await;
}

#[laravel::test]
async fn entities_are_seen_as_characters_and_the_source_keeps_only_some(app: Application) {
    app.visit(INSTALL)
        .assert_see_in(
            "#snippet",
            "<script src=\"https://cdn.lantern.example/v2.js\" data-key=\"lnt_live_4f9a\"></script>",
        )
        .assert_see_in(
            "#snippet",
            "if (lantern.isOn('new-checkout') && cart.total > 50) { showNewCheckout(); }",
        )
        .assert_source_in_has(
            "#snippet",
            "&lt;script src=\"https://cdn.lantern.example/v2.js\" data-key=\"lnt_live_4f9a\"&gt;&lt;/script&gt;",
        )
        .assert_source_in_has("#snippet", "lantern.isOn('new-checkout') &amp;&amp; cart.total &gt; 50")
        .assert_source_in_missing("#snippet", "&quot;")
        .assert_source_in_missing("#snippet", "&#39;")
        .assert_source_in_missing("#snippet", "<script")
        .assert_see_in(
            "#copyright",
            "© 2026 Lantern Labs, Inc. · Made in Berlin & San Francisco",
        )
        .assert_source_in_has(
            "#copyright",
            "© 2026 Lantern Labs, Inc. · Made in Berlin &amp; San Francisco",
        )
        .assert_source_missing("&copy;")
        .assert_see_in("#fn-latency", "40 µs")
        .assert_source_in_has("#fn-latency", "40&nbsp;µs")
        .await;
}
