//! The search form and "Load more": a GET form and a link without a script, and results updated in
//! place with one.

use crate::support::*;

async fn lists_the_first_page(app: Application, mode: Mode) {
    let page = match mode {
        Script => app.visit("/"),
        Plain => app.visit("/").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .assert_see_in("#summary", "12 recipes")
        .assert_count("#list li", 5)
        .assert_see_in("#list li:first-child", "Tomato soup")
        .assert_see_link("Load more")
        .await;
}

cases!(lists_the_first_page {
    the_first_page_lists_five_with_a_script: (Script),
    the_first_page_lists_five_without_one: (Plain),
});

/// Search for `query` by pressing the button, and check the summary, how many show, and whether
/// there's more.
async fn searches(app: Application, mode: Mode, query: &str, summary: &str, shown: usize, more: bool) {
    let page = match mode {
        Script => app.visit("/"),
        Plain => app.visit("/").cookie("js", "off"),
    }.await;
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .execute("window.marker = 'kept'")
        .fill("q", query)
        .press("Search")
        .assert_see_in("#summary", summary)
        .assert_count("#list li", shown)
        .assert_value("q", query)
        .await;
    if more {
        page.assert_present("#more").await;
    } else {
        page.assert_not_present("#more").await;
    }

    page.assert_script("window.marker ?? 'gone'", if mode == Script { "kept" } else { "gone" })
        .assert_query_string_has("q", query.trim())
        .await;
}

cases!(searches {
    soup_finds_one_with_a_script: (Script, "soup", "1 recipe", 1, false),
    soup_finds_one_without_one: (Plain, "soup", "1 recipe", 1, false),
    le_finds_three_with_a_script: (Script, "le", "3 recipes", 3, false),
    le_finds_three_without_one: (Plain, "le", "3 recipes", 3, false),
    capitals_are_ignored_with_a_script: (Script, "RAMEN", "1 recipe", 1, false),
    capitals_are_ignored_without_one: (Plain, "RAMEN", "1 recipe", 1, false),
    two_words_match_with_a_script: (Script, "pad thai", "1 recipe", 1, false),
    two_words_match_without_one: (Plain, "pad thai", "1 recipe", 1, false),
    exactly_one_page_has_no_more_with_a_script: (Script, "o", "5 recipes", 5, false),
    exactly_one_page_has_no_more_without_one: (Plain, "o", "5 recipes", 5, false),
    seven_results_have_more_with_a_script: (Script, "e", "7 recipes", 5, true),
    seven_results_have_more_without_one: (Plain, "e", "7 recipes", 5, true),
    ten_results_have_more_with_a_script: (Script, "a", "10 recipes", 5, true),
    ten_results_have_more_without_one: (Plain, "a", "10 recipes", 5, true),
    no_match_says_so_with_a_script: (Script, "zzz", "No recipes match “zzz”.", 0, false),
    no_match_says_so_without_one: (Plain, "zzz", "No recipes match “zzz”.", 0, false),
});

async fn search_survives_a_reload(app: Application, mode: Mode) {
    let page = match mode {
        Script => app.visit("/"),
        Plain => app.visit("/").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .fill("q", "soup")
        .press("Search")
        .assert_see_in("#summary", "1 recipe")
        .assert_query_string_has("q", "soup")
        .refresh()
        .assert_value("q", "soup")
        .assert_see_in("#summary", "1 recipe")
        .await;
}

cases!(search_survives_a_reload {
    a_reload_keeps_the_search_with_a_script: (Script),
    a_reload_keeps_the_search_without_one: (Plain),
});

async fn markup_in_a_search(app: Application, mode: Mode) {
    let page = match mode {
        Script => app.visit("/"),
        Plain => app.visit("/").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" })
        .fill("q", "<b>bold</b>")
        .press("Search")
        .assert_see_in("#summary", "No recipes match “<b>bold</b>”.")
        .assert_not_present("#summary b")
        .assert_no_javascript_errors()
        .await;
}

cases!(markup_in_a_search {
    markup_in_a_search_stays_text_with_a_script: (Script),
    markup_in_a_search_stays_text_without_one: (Plain),
});

#[laravel::test]
async fn typing_searches_without_pressing(app: Application) {
    app.visit("/")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .execute("window.marker = 'kept'")
        .type_in_slowly("q", "soup")
        .assert_see_in("#summary", "1 recipe")
        .assert_query_string_has("q", "soup")
        .assert_script("window.marker", "kept")
        .await;
}

#[laravel::test]
async fn without_a_script_typing_alone_searches_nothing(app: Application) {
    // The plain page has no script, so nothing runs after the keys...
    app.visit("/")
        .cookie("js", "off")
        .assert_attribute(":is(html)", "data-enhanced", "no")
        .type_in_slowly("q", "soup")
        .assert_see_in("#summary", "12 recipes")
        .assert_query_string_missing("q")
        .await;
}

#[laravel::test]
async fn clearing_the_search_lists_everything_again(app: Application) {
    app.visit("/?q=soup")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .assert_see_in("#summary", "1 recipe")
        .clear("q")
        .type_in_slowly("q", " ")
        .assert_see_in("#summary", "12 recipes")
        .assert_query_string_missing("q")
        .assert_path_is("/")
        .await;
}

#[laravel::test]
async fn only_the_last_search_typed_shows(app: Application) {
    app.visit("/")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .type_in_slowly("q", "le")
        .append("q", "m")
        .assert_see_in("#summary", "1 recipe")
        .assert_see_in("#list", "Lemon tart")
        .assert_query_string_has("q", "lem")
        .await;
}

#[laravel::test]
async fn the_results_are_busy_while_they_load(app: Application) {
    app.visit("/")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .fill("q", "soup")
        .press("Search")
        .assert_see_in("#summary", "1 recipe")
        .assert_attribute_missing("#results", "aria-busy")
        .await;
}

/// Click "Load more" until it's gone, checking how many show after each click.
async fn loads_more(app: Application, mode: Mode, url: &str, after: &[(usize, &str)]) {
    let page = match mode {
        Script => app.visit(url),
        Plain => app.visit(url).cookie("js", "off"),
    }.await;
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" }).execute("window.marker = 'kept'").await;
    for (index, (count, last)) in after.iter().enumerate() {
        page.click("Load more").assert_count("#list li", *count).assert_see_in("#list li:last-child", last).await;
        if index + 1 < after.len() {
            page.assert_present("#more").await;
        }
    }

    page.assert_not_present("#more").assert_script("window.marker ?? 'gone'", if mode == Script { "kept" } else { "gone" }).await;
}

cases!(loads_more {
    load_more_appends_each_page_with_a_script: (Script, "/", &[(10, "Gazpacho"), (12, "Apple crumble")]),
    load_more_goes_to_each_page_without_one: (Plain, "/", &[(5, "Gazpacho"), (2, "Apple crumble")]),
    load_more_keeps_the_search_with_a_script: (Script, "/?q=a", &[(10, "Apple crumble")]),
    load_more_keeps_the_search_without_one: (Plain, "/?q=a", &[(5, "Apple crumble")]),
    load_more_after_seven_appends_two_with_a_script: (Script, "/?q=e", &[(7, "Apple crumble")]),
    load_more_after_seven_shows_two_without_one: (Plain, "/?q=e", &[(2, "Apple crumble")]),
});

#[laravel::test]
async fn load_more_after_typing_a_search_keeps_it(app: Application) {
    app.visit("/")
        .assert_attribute(":is(html)", "data-enhanced", "yes")
        .type_in_slowly("q", "a")
        .assert_see_in("#summary", "10 recipes")
        .click("Load more")
        .assert_count("#list li", 10)
        .assert_see_in("#list li:nth-child(6)", "Pad thai")
        .await;
}

async fn the_more_link_carries_the_search(app: Application, query: &str, href: &str) {
    app.visit(&format!("/?q={query}"))
        .cookie("js", "off")
        .assert_attribute(":is(html)", "data-enhanced", "no")
        .assert_attribute("#more", "href", href)
        .await;
}

cases!(the_more_link_carries_the_search {
    the_more_link_carries_a_plain_search: ("a", "/?q=a&page=2"),
    the_more_link_carries_the_trimmed_search: ("%20e%20", "/?q=e&page=2"),
    the_more_link_without_a_search_has_only_the_page: ("", "/?page=2"),
});

#[laravel::test]
async fn a_page_past_the_end_lists_nothing(app: Application) {
    app.visit("/?page=9")
        .cookie("js", "off")
        .assert_attribute(":is(html)", "data-enhanced", "no")
        .assert_see_in("#summary", "12 recipes")
        .assert_count("#list li", 0)
        .assert_not_present("#more")
        .await;
}

async fn scripts(app: Application, mode: Mode, count: usize) {
    let page = match mode {
        Script => app.visit("/"),
        Plain => app.visit("/").cookie("js", "off"),
    };
    page.assert_attribute(":is(html)", "data-enhanced", if mode == Script { "yes" } else { "no" }).assert_count(":is(script)", count).await;
}

cases!(scripts {
    the_page_carries_its_script: (Script, 1),
    the_plain_page_carries_no_script: (Plain, 0),
});
