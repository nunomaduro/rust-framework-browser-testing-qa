use crate::support::*;

/// The debounced search shows the fruit that start with the query.
async fn finds(app: Application, query: &str, count: usize, first: &str) {
    app.visit("/search")
        .await
        .fill("q", query)
        .assert_see_in("#for", &format!("Results for \"{}\"", query.to_lowercase()))
        .assert_count("#results li", count)
        .assert_see_in("#results li:first-child", first)
        .assert_missing("#searching")
        .await;
}

cases!(finds {
    fruit_starting_with_a: ("a", 2, "Apple"),
    fruit_starting_with_b: ("b", 2, "Banana"),
    fruit_starting_with_bl: ("bl", 1, "Blueberry"),
    fruit_starting_with_c: ("c", 1, "Cherry"),
    fruit_starting_with_l: ("l", 2, "Lemon"),
    fruit_starting_with_li: ("li", 1, "Lime"),
    fruit_starting_with_m: ("m", 2, "Mango"),
    fruit_starting_with_me: ("me", 1, "Melon"),
    fruit_starting_with_pea: ("pea", 1, "Peach"),
    fruit_in_capitals: ("GRA", 1, "Grape"),
    fruit_starting_with_kiwi: ("kiwi", 1, "Kiwi"),
    fruit_that_dont_exist: ("xyz", 1, "No fruit"),
});

#[laravel::test]
async fn typing_slowly_sends_one_search(app: Application) {
    app.visit("/search")
        .await
        .type_slowly("q", "mel")
        .assert_see_in("#for", "Results for \"mel\"")
        .assert_see_in("#requests", "1")
        .await;
}

#[laravel::test]
async fn the_search_says_it_is_searching(app: Application) {
    app.visit("/search").await.fill("q", "a").assert_visible("#searching").assert_missing("#searching").await;
}

#[laravel::test]
async fn a_late_answer_to_an_older_search_is_ignored(app: Application) {
    let page = app
        .visit("/search")
        .await
        .fill("q", "b")
        .assert_see_in("#requests", "1")
        .append("q", "l")
        .assert_see_in("#requests", "2")
        .assert_see_in("#for", "Results for \"bl\"")
        .await;
    // The answer for "b" is slower, so it arrives after the one for "bl"...
    page.script("() => new Promise((resolve) => setTimeout(resolve, 1000))").await;

    page.assert_see_in("#for", "Results for \"bl\"").assert_count("#results li", 1).await;
}

#[laravel::test]
async fn clearing_the_search_shows_everything(app: Application) {
    app.visit("/search")
        .await
        .fill("q", "kiwi")
        .assert_count("#results li", 1)
        .fill("q", "")
        .assert_see_in("#for", "Results for \"\"")
        .assert_count("#results li", 12)
        .await;
}
