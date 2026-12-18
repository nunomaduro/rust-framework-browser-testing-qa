use crate::support::*;

#[laravel::test]
async fn the_edit_form_holds_the_books_values(app: Application) {
    let books = catalogue().await;
    let cosmos = &books[2];

    app.visit(&format!("/books/{}/edit", cosmos.id))
        .await
        .assert_value("title", "Cosmos")
        .assert_selected("author_id", &cosmos.author_id.to_string())
        .assert_radio_selected("genre", "science")
        .assert_value("year", "1980")
        .assert_value("pages", "396")
        .assert_button_enabled("Save changes")
        .await;
}

/// Changing one field saves it and leaves the others alone.
async fn saves(app: Application, field: &str, value: &str, shown_in: &str) {
    let books = catalogue().await;
    let cosmos = &books[2];

    app.visit(&format!("/books/{}/edit", cosmos.id))
        .await
        .fill(field, value)
        .press("Save changes")
        .assert_path_is(&format!("/books/{}", cosmos.id))
        .assert_see_in("[role=status]", "Changes saved.")
        .assert_see_in(shown_in, value)
        .assert_see_in("#author", "Carl Sagan")
        .await;
}

cases!(saves {
    editing_the_title: ("title", "Cosmos: A Personal Voyage", "#title"),
    editing_the_year: ("year", "1981", "#year"),
    editing_the_pages: ("pages", "400", "#pages"),
    editing_the_title_to_unicode: ("title", "Kosmos ✨", "#title"),
});

#[laravel::test]
async fn keeping_the_same_title_is_allowed(app: Application) {
    let books = catalogue().await;

    app.visit(&format!("/books/{}/edit", books[2].id))
        .await
        .fill("pages", "397")
        .press("Save changes")
        .assert_see("Changes saved.")
        .assert_see_in("#title", "Cosmos")
        .await;
}

#[laravel::test]
async fn another_books_title_is_rejected(app: Application) {
    let books = catalogue().await;

    app.visit(&format!("/books/{}/edit", books[2].id))
        .await
        .fill("title", "Orlando")
        .press("Save changes")
        .assert_path_is(&format!("/books/{}/edit", books[2].id))
        .assert_see_in("#title-error", "The title has already been taken.")
        .assert_value("title", "Orlando")
        .await;

    assert_eq!(Book::find(books[2].id).await.unwrap().unwrap().title, "Cosmos");
}

#[laravel::test]
async fn changing_the_genre_saves_it(app: Application) {
    let books = catalogue().await;

    app.visit(&format!("/books/{}/edit", books[2].id))
        .await
        .radio("genre", "history")
        .assert_radio_selected("genre", "history")
        .press("Save changes")
        .assert_see_in("#genre", "history")
        .await;
}

#[laravel::test]
async fn changing_the_author_moves_the_book(app: Application) {
    let books = catalogue().await;

    app.visit(&format!("/books/{}/edit", books[2].id))
        .await
        .select("author_id", "Virginia Woolf")
        .press("Save changes")
        .assert_see_in("#author", "Virginia Woolf")
        .click("Authors")
        .assert_see("Virginia Woolf (3 books)")
        .assert_see("Carl Sagan (1 books)")
        .await;
}

async fn edit_is_rejected(app: Application, field: &str, value: &str, message: &str) {
    let books = catalogue().await;

    app.visit(&format!("/books/{}/edit", books[2].id))
        .await
        .fill(field, value)
        .press("Save changes")
        .assert_see_in(&format!("#{field}-error"), message)
        .assert_dont_see("Changes saved.")
        .await;
}

cases!(edit_is_rejected {
    clearing_the_title_is_rejected: ("title", "", "The title field is required."),
    a_year_out_of_range_is_rejected_on_edit: ("year", "3000", "must be between 1450 and 2026"),
    zero_pages_are_rejected_on_edit: ("pages", "0", "must be at least 1"),
});

#[laravel::test]
async fn a_rejected_edit_keeps_the_other_values(app: Application) {
    let books = catalogue().await;

    app.visit(&format!("/books/{}/edit", books[2].id))
        .await
        .fill("title", "")
        .fill("pages", "450")
        .press("Save changes")
        .assert_value("title", "")
        .assert_value("pages", "450")
        .assert_value("year", "1980")
        .assert_radio_selected("genre", "science")
        .await;
}

#[laravel::test]
async fn an_edit_changes_only_its_own_row(app: Application) {
    let books = catalogue().await;

    app.visit(&format!("/books/{}/edit", books[2].id))
        .await
        .fill("pages", "999")
        .press("Save changes")
        .assert_see_in("#pages", "999")
        .await;

    assert_eq!(Book::find(books[3].id).await.unwrap().unwrap().pages, 429);
}
