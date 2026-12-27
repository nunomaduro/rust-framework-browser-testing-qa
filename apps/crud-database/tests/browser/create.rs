use crate::support::*;

/// A valid book is stored, and the page shows it with a status message.
async fn adds(app: Application, title: &str, genre: &str, year: &str, pages: &str) {
    create!(Author { name: "Ursula K. Le Guin" }).await.expect("the author should be created");
    app.visit("/books/create")
        .fill("title", title)
        .select("author_id", "Ursula K. Le Guin")
        .radio("genre", genre)
        .fill("year", year)
        .fill("pages", pages)
        .press("Add book")
        .assert_path_begins_with("/books/")
        .assert_title(title)
        .assert_see_in("[role=status]", &format!("“{title}” was added."))
        .assert_see_in("#title", title)
        .assert_see_in("#author", "Ursula K. Le Guin")
        .assert_see_in("#genre", genre)
        .assert_see_in("#year", year)
        .assert_see_in("#pages", pages)
        .assert_see_in("#availability", "Available")
        .await;

    let stored = Book::query().filter(Book::title.eq(title)).get().await.unwrap();
    assert_eq!(stored.len(), 1);
}

cases!(adds {
    adding_a_fiction_book: ("The Dispossessed", "fiction", "1974", "387"),
    adding_a_mystery_book: ("The Lathe of Heaven", "mystery", "1971", "184"),
    adding_a_science_book: ("Always Coming Home", "science", "1985", "523"),
    adding_a_history_book: ("Lavinia", "history", "2008", "279"),
    adding_a_poetry_book: ("Late in the Day", "poetry", "2016", "120"),
    adding_the_earliest_year: ("Incunable", "history", "1450", "300"),
    adding_the_latest_year: ("Brand New", "fiction", "2026", "1"),
    adding_the_most_pages: ("Doorstop", "fiction", "2000", "5000"),
    adding_a_title_with_accents: ("Les Misérables", "fiction", "1862", "1462"),
    adding_a_title_with_markup: ("<i>Italic</i>", "fiction", "2001", "200"),
    adding_a_title_with_quotes: ("\"Quoted\" & 'Single'", "fiction", "2002", "201"),
    adding_a_cjk_title: ("三体", "science", "2008", "302"),
});

#[laravel::test]
async fn the_form_lists_the_authors_in_order(app: Application) {
    create!(Author { name: "Zadie Smith" }).await.expect("the author should be created");
    create!(Author { name: "Chinua Achebe" }).await.expect("the author should be created");
    let page = app.visit("/books/create").assert_count("#author_id option", 3).await;

    assert_eq!(page.text("#author_id option:nth-child(2)").await, "Chinua Achebe");
    assert_eq!(page.text("#author_id option:nth-child(3)").await, "Zadie Smith");
}

#[laravel::test]
async fn the_form_starts_empty(app: Application) {
    app.visit("/books/create")
        .assert_title("Add a book")
        .assert_value("title", "")
        .assert_selected("author_id", "")
        .assert_radio_not_selected("genre")
        .assert_value("year", "")
        .assert_value("pages", "")
        .assert_button_enabled("Add book")
        .await;
}

/// A rejected book shows the field's error and keeps what the user typed.
async fn is_rejected(app: Application, title: &str, genre: &str, year: &str, pages: &str, field: &str, message: &str) {
    create!(Author { name: "Ursula K. Le Guin" }).await.expect("the author should be created");
    let existing = create!(Author { name: "Existing Author" }).await.expect("the author should be created");
    book(&existing, "Taken Title", Genre::Fiction, 2000, 100).await;
    let page = app.visit("/books/create")
        .fill("title", title)
        .select("author_id", "Ursula K. Le Guin")
        .await;
    if !genre.is_empty() {
        page.radio("genre", genre).await;
    }
    page.fill("year", year)
        .fill("pages", pages)
        .press("Add book")
        .assert_path_is("/books/create")
        .assert_see_in(&format!("#{field}-error"), message)
        .assert_value("title", title.trim())
        .assert_value("year", year)
        .assert_value("pages", pages)
        .await;

    assert_eq!(Book::query().count().await.unwrap(), 1);
}

cases!(is_rejected {
    a_missing_title_is_rejected: ("", "fiction", "2000", "100", "title", "The title field is required."),
    a_blank_title_is_rejected: ("   ", "fiction", "2000", "100", "title", "The title field is required."),
    a_taken_title_is_rejected: ("Taken Title", "fiction", "2000", "100", "title", "The title has already been taken."),
    a_title_over_a_hundred_characters_is_rejected: (&"x".repeat(101), "fiction", "2000", "100", "title", "must not be greater than 100 characters"),
    a_missing_genre_is_rejected: ("No Genre", "", "2000", "100", "genre", "The genre field is required."),
    a_year_before_printing_is_rejected: ("Too Early", "fiction", "1449", "100", "year", "must be between 1450 and 2026"),
    a_year_in_the_future_is_rejected: ("Too Late", "fiction", "2027", "100", "year", "must be between 1450 and 2026"),
    a_missing_year_is_rejected: ("No Year", "fiction", "", "100", "year", "The year field is required."),
    zero_pages_are_rejected: ("Empty", "fiction", "2000", "0", "pages", "must be at least 1"),
    too_many_pages_are_rejected: ("Endless", "fiction", "2000", "5001", "pages", "must not be greater than 5000"),
    missing_pages_are_rejected: ("No Pages", "fiction", "2000", "", "pages", "The pages field is required."),
});

#[laravel::test]
async fn a_missing_author_is_rejected(app: Application) {
    create!(Author { name: "Ursula K. Le Guin" }).await.expect("the author should be created");
    app.visit("/books/create")
        .fill("title", "Orphan")
        .radio("genre", "fiction")
        .fill("year", "2000")
        .fill("pages", "100")
        .press("Add book")
        .assert_see_in("#author_id-error", "The author id field is required.")
        .assert_selected("author_id", "")
        .await;
}

#[laravel::test]
async fn an_author_that_does_not_exist_is_rejected(app: Application) {
    create!(Author { name: "Ursula K. Le Guin" }).await.expect("the author should be created");
    app.visit("/books/create")
        .execute("document.querySelector('#author_id option:nth-child(2)').value = '999999'")
        .fill("title", "Ghost Written")
        .select("author_id", "Ursula K. Le Guin")
        .radio("genre", "fiction")
        .fill("year", "2000")
        .fill("pages", "100")
        .press("Add book")
        .assert_present("#author_id-error")
        .await;
    assert_eq!(Book::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn a_rejected_form_keeps_the_chosen_author_and_genre(app: Application) {
    let le_guin = create!(Author { name: "Ursula K. Le Guin" }).await.expect("the author should be created");
    app.visit("/books/create")
        .fill("title", "")
        .select("author_id", "Ursula K. Le Guin")
        .radio("genre", "poetry")
        .fill("year", "2000")
        .fill("pages", "100")
        .press("Add book")
        .assert_see("The title field is required.")
        .assert_selected("author_id", &le_guin.id.to_string())
        .assert_radio_selected("genre", "poetry")
        .await;
}

#[laravel::test]
async fn an_empty_form_shows_every_error(app: Application) {
    app.visit("/books/create")
        .press("Add book")
        .assert_present("#title-error")
        .assert_present("#author_id-error")
        .assert_present("#genre-error")
        .assert_present("#year-error")
        .assert_present("#pages-error")
        .assert_count(".error", 5)
        .await;
}

#[laravel::test]
async fn fixing_the_errors_adds_the_book(app: Application) {
    create!(Author { name: "Ursula K. Le Guin" }).await.expect("the author should be created");

    app.visit("/books/create")
        .press("Add book")
        .assert_count(".error", 5)
        .fill("title", "Fixed")
        .select("author_id", "Ursula K. Le Guin")
        .radio("genre", "fiction")
        .fill("year", "1999")
        .fill("pages", "99")
        .press("Add book")
        .assert_title("Fixed")
        .assert_see("“Fixed” was added.")
        .await;
}

#[laravel::test]
async fn a_new_book_appears_in_the_catalogue(app: Application) {
    create!(Author { name: "Ursula K. Le Guin" }).await.expect("the author should be created");
    app.visit("/books/create")
        .fill("title", "Earthsea")
        .select("author_id", "Ursula K. Le Guin")
        .radio("genre", "fiction")
        .fill("year", "1968")
        .fill("pages", "205")
        .press("Add book")
        .click("Books")
        .assert_see_in("#total", "1 books in the catalogue")
        .assert_see_in("#books", "Earthsea")
        .assert_see_in("#books", "Ursula K. Le Guin")
        .await;
}
