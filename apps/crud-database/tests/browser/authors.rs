use crate::support::*;

#[laravel::test]
async fn no_authors_yet(app: Application) {
    app.visit("/authors").assert_see("No authors yet.").await;
}

#[laravel::test]
async fn authors_show_their_book_counts(app: Application) {
    catalogue().await;
    create!(Author { name: "Unpublished" }).await.expect("the author should be created");

    app.visit("/authors")
        .assert_count("#authors li", 4)
        .assert_see("Agatha Christie (2 books)")
        .assert_see("Carl Sagan (2 books)")
        .assert_see("Virginia Woolf (2 books)")
        .assert_see("Unpublished (0 books)")
        .await;
}

async fn adds_author(app: Application, name: &str) {
    app.visit("/authors")
        .fill("name", name)
        .press("Add author")
        .assert_path_is("/authors")
        .assert_see_in("[role=status]", &format!("{name} was added."))
        .assert_see_in("#authors", &format!("{name} (0 books)"))
        .await;
}

cases!(adds_author {
    adding_an_author: ("Octavia Butler"),
    adding_an_author_with_initials: ("N. K. Jemisin"),
    adding_an_author_with_accents: ("Gabriel García Márquez"),
    adding_an_author_with_markup: ("<u>Underlined</u>"),
});

async fn author_is_rejected(app: Application, name: &str, message: &str) {
    create!(Author { name: "Taken Name" }).await.expect("the author should be created");

    app.visit("/authors")
        .fill("name", name)
        .press("Add author")
        .assert_see_in("#name-error", message)
        .assert_count("#authors li", 1)
        .await;
}

cases!(author_is_rejected {
    an_empty_author_is_rejected: ("", "The name field is required."),
    a_taken_author_is_rejected: ("Taken Name", "The name has already been taken."),
    a_long_author_is_rejected: ("An author name that is far, far longer than sixty characters in all", "must not be greater than 60 characters"),
});

#[laravel::test]
async fn a_new_author_appears_in_the_book_form(app: Application) {
    let page = app.visit("/authors")
        .fill("name", "Octavia Butler")
        .press("Add author")
        .assert_see("Octavia Butler was added.")
        .await;
    let butler = Author::query().first().await.unwrap().unwrap();

    page.click("Add a book")
        .select("author_id", "Octavia Butler")
        .assert_selected("author_id", &butler.id.to_string())
        .await;
}
