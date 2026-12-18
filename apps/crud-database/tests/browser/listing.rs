use crate::support::*;

#[laravel::test]
async fn the_home_page_redirects_to_the_books(app: Application) {
    app.visit("/").await.assert_path_is("/books").assert_title("Books").await;
}

#[laravel::test]
async fn an_empty_catalogue_says_so(app: Application) {
    app.visit("/books")
        .await
        .assert_see_in("#total", "0 books in the catalogue")
        .assert_see_in("#empty", "No books match.")
        .assert_not_present("#books")
        .assert_see_in("#page", "Page 1 of 1")
        .await;
}

#[laravel::test]
async fn the_catalogue_lists_every_book_with_its_author(app: Application) {
    catalogue().await;

    app.visit("/books")
        .await
        .assert_see_in("#total", "6 books in the catalogue")
        .assert_count("#books tbody tr", 6)
        .assert_see_in("#books", "Cosmos")
        .assert_see_in("#books", "Carl Sagan")
        .assert_see_in("#books", "Virginia Woolf")
        .assert_see_in("#books", "Agatha Christie")
        .await;
}

#[laravel::test]
async fn a_row_shows_every_column(app: Application) {
    let books = catalogue().await;
    let cosmos = &books[2];

    app.visit("/books")
        .await
        .assert_see_in(&format!("@book-{}", cosmos.id), "Cosmos")
        .assert_see_in(&format!("@book-{}", cosmos.id), "Carl Sagan")
        .assert_see_in(&format!("@book-{}", cosmos.id), "science")
        .assert_see_in(&format!("@book-{}", cosmos.id), "1980")
        .assert_see_in(&format!("@book-{}", cosmos.id), "396")
        .assert_see_in(&format!("@book-{}", cosmos.id), "Available")
        .await;
}

#[laravel::test]
async fn books_are_sorted_by_title_by_default(app: Application) {
    catalogue().await;
    let page = app.visit("/books").await;

    assert_eq!(page.text("#books tbody tr:first-child td:first-child").await, "And Then There Were None");
    assert_eq!(page.text("#books tbody tr:last-child td:first-child").await, "Pale Blue Dot");
}

/// Sorting puts `first` at the top and `last` at the bottom.
async fn sorts(app: Application, sort: &str, first: &str, last: &str) {
    catalogue().await;
    let page = app
        .visit("/books")
        .await
        .select("sort", sort)
        .press("Filter")
        .assert_query_string_has("sort", sort)
        .assert_selected("sort", sort)
        .await;

    assert_eq!(page.text("#books tbody tr:first-child td:first-child").await, first);
    assert_eq!(page.text("#books tbody tr:last-child td:first-child").await, last);
}

cases!(sorts {
    sorting_by_title: ("title", "And Then There Were None", "Pale Blue Dot"),
    sorting_by_newest: ("newest", "Pale Blue Dot", "Mrs Dalloway"),
    sorting_by_oldest: ("oldest", "Mrs Dalloway", "Pale Blue Dot"),
    sorting_by_longest: ("longest", "Pale Blue Dot", "Mrs Dalloway"),
});

#[laravel::test]
async fn an_unknown_sort_falls_back_to_title(app: Application) {
    catalogue().await;
    let page = app.visit("/books?sort=bogus").await.assert_count("#books tbody tr", 6).await;

    assert_eq!(page.text("#books tbody tr:first-child td:first-child").await, "And Then There Were None");
}

/// Searching the titles finds the books that contain `query`.
async fn searches(app: Application, query: &str, expected: &[&str]) {
    catalogue().await;
    let mut page = app
        .visit("/books")
        .await
        .fill("q", query)
        .press("Filter")
        .assert_query_string_has("q", query)
        .assert_value("q", query)
        .await;

    if expected.is_empty() {
        page.assert_see("No books match.").await;
        return;
    }
    page = page.assert_count("#books tbody tr", expected.len()).await;
    for title in expected {
        page = page.assert_see_in("#books", title).await;
    }
}

cases!(searches {
    searching_a_whole_title: ("Cosmos", &["Cosmos"]),
    searching_part_of_a_title: ("Blue", &["Pale Blue Dot"]),
    searching_ignores_case: ("cOsMoS", &["Cosmos"]),
    searching_a_common_word: ("the", &["Murder on the Orient Express", "And Then There Were None"]),
    searching_one_letter: ("O", &["Murder on the Orient Express", "And Then There Were None", "Cosmos", "Pale Blue Dot", "Mrs Dalloway", "Orlando"]),
    searching_with_no_match: ("Dune", &[]),
    searching_a_percent_sign_matches_only_itself: ("%", &[]),
    searching_an_underscore_matches_only_itself: ("_", &[]),
    searching_markup_matches_nothing: ("<b>", &[]),
});

#[laravel::test]
async fn pressing_enter_in_the_search_box_searches(app: Application) {
    catalogue().await;

    app.visit("/books")
        .await
        .fill("q", "Orlando")
        .keys("#q", "Enter")
        .assert_query_string_has("q", "Orlando")
        .assert_count("#books tbody tr", 1)
        .await;
}

/// Filtering by genre lists only that genre's books.
async fn filters_by_genre(app: Application, genre: &str, count: usize) {
    catalogue().await;
    let page = app
        .visit("/books")
        .await
        .select("genre", genre)
        .press("Filter")
        .assert_query_string_has("genre", genre)
        .assert_selected("genre", genre)
        .await;

    if count == 0 {
        page.assert_see("No books match.").await;
    } else {
        page.assert_count("#books tbody tr", count).assert_dont_see_in("#books", "Lent out").await;
    }
}

cases!(filters_by_genre {
    filtering_mystery: ("mystery", 2),
    filtering_science: ("science", 2),
    filtering_fiction: ("fiction", 2),
    filtering_history_finds_none: ("history", 0),
    filtering_poetry_finds_none: ("poetry", 0),
});

#[laravel::test]
async fn filtering_by_genre_label_selects_the_option(app: Application) {
    catalogue().await;

    app.visit("/books")
        .await
        .select("genre", "Science")
        .press("Filter")
        .assert_query_string_has("genre", "science")
        .assert_count("#books tbody tr", 2)
        .await;
}

#[laravel::test]
async fn an_unknown_genre_in_the_url_is_ignored(app: Application) {
    catalogue().await;

    app.visit("/books?genre=cookbooks").await.assert_count("#books tbody tr", 6).await;
}

#[laravel::test]
async fn search_and_genre_combine(app: Application) {
    catalogue().await;

    app.visit("/books")
        .await
        .fill("q", "o")
        .select("genre", "fiction")
        .press("Filter")
        .assert_count("#books tbody tr", 2)
        .assert_see_in("#books", "Orlando")
        .assert_see_in("#books", "Mrs Dalloway")
        .await;
}

#[laravel::test]
async fn genre_and_sort_combine(app: Application) {
    catalogue().await;
    let page = app
        .visit("/books")
        .await
        .select("genre", "science")
        .select("sort", "oldest")
        .press("Filter")
        .await;

    assert_eq!(page.text("#books tbody tr:first-child td:first-child").await, "Cosmos");
    assert_eq!(page.text("#books tbody tr:last-child td:first-child").await, "Pale Blue Dot");
}

#[laravel::test]
async fn available_only_hides_lent_books(app: Application) {
    let books = catalogue().await;
    let mut cosmos = books[2].clone();
    laravel::model::update!(cosmos { available: false }).await.unwrap();

    app.visit("/books")
        .await
        .assert_see_in("#books", "Lent out")
        .check("available")
        .press("Filter")
        .assert_query_string_has("available", "true")
        .assert_checked("available")
        .assert_count("#books tbody tr", 5)
        .assert_dont_see_in("#books", "Cosmos")
        .await;
}

#[laravel::test]
async fn reset_clears_every_filter(app: Application) {
    catalogue().await;

    app.visit("/books?q=Cosmos&genre=science&sort=newest")
        .await
        .assert_count("#books tbody tr", 1)
        .click("Reset")
        .assert_path_is("/books")
        .assert_query_string_missing("q")
        .assert_query_string_missing("genre")
        .assert_value("q", "")
        .assert_selected("genre", "")
        .assert_count("#books tbody tr", 6)
        .await;
}

#[laravel::test]
async fn going_back_restores_the_previous_filter(app: Application) {
    catalogue().await;

    app.visit("/books")
        .await
        .select("genre", "mystery")
        .press("Filter")
        .assert_count("#books tbody tr", 2)
        .select("genre", "science")
        .press("Filter")
        .assert_query_string_has("genre", "science")
        .back()
        .assert_query_string_has("genre", "mystery")
        .assert_see_in("#books", "Orient Express")
        .forward()
        .assert_query_string_has("genre", "science")
        .assert_see_in("#books", "Cosmos")
        .await;
}

#[laravel::test]
async fn clicking_a_title_opens_the_book(app: Application) {
    let books = catalogue().await;

    app.visit("/books")
        .await
        .click("Cosmos")
        .assert_path_is(&format!("/books/{}", books[2].id))
        .assert_title("Cosmos")
        .await;
}

#[laravel::test]
async fn the_total_counts_every_book_whatever_the_filter(app: Application) {
    catalogue().await;

    app.visit("/books?genre=science")
        .await
        .assert_count("#books tbody tr", 2)
        .assert_see_in("#total", "6 books in the catalogue")
        .await;
}

#[laravel::test]
async fn the_nav_links_reach_every_section(app: Application) {
    app.visit("/books")
        .await
        .click("Authors")
        .assert_path_is("/authors")
        .click("Add a book")
        .assert_path_is("/books/create")
        .click("Books")
        .assert_path_is("/books")
        .await;
}
