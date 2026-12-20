use crate::support::*;

#[laravel::test]
async fn confirming_deletes_the_book(app: Application) {
    let books = catalogue().await;
    app.visit(&format!("/books/{}", books[2].id))
        .await
        .press("Delete")
        .assert_dialog_opened("Delete this book?")
        .accept_dialog()
        .assert_path_is("/books")
        .assert_see_in("[role=status]", "“Cosmos” was deleted.")
        .assert_see_in("#total", "5 books in the catalogue")
        .assert_dont_see_in("#books", "Cosmos")
        .await;

    assert!(Book::find(books[2].id).await.unwrap().is_none());
}

#[laravel::test]
async fn cancelling_keeps_the_book(app: Application) {
    let books = catalogue().await;
    app.visit(&format!("/books/{}", books[2].id))
        .await
        .press("Delete")
        .assert_dialog_opened("Delete this book?")
        .dismiss_dialog()
        .assert_path_is(&format!("/books/{}", books[2].id))
        .assert_see_in("#title", "Cosmos")
        .await;

    assert!(Book::find(books[2].id).await.unwrap().is_some());
}

#[laravel::test]
async fn a_deleted_book_is_not_found(app: Application) {
    let books = catalogue().await;
    app.visit(&format!("/books/{}", books[0].id))
        .await
        .click("@delete")
        .accept_dialog()
        .assert_path_is("/books")
        .navigate(&format!("/books/{}", books[0].id))
        .assert_title_contains("404")
        .await;
}

/// Deleting each book in turn leaves the others.
async fn deletes_one(app: Application, index: usize, remaining: usize) {
    let books = catalogue().await;
    app.visit(&format!("/books/{}", books[index].id))
        .await
        .press("Delete")
        .accept_dialog()
        .assert_see(&format!("“{}” was deleted.", books[index].title))
        .assert_count("#books tbody tr", remaining)
        .await;
}

cases!(deletes_one {
    deleting_the_first_book: (0, 5),
    deleting_the_second_book: (1, 5),
    deleting_the_fifth_book: (4, 5),
    deleting_the_last_book: (5, 5),
});

#[laravel::test]
async fn deleting_every_book_empties_the_catalogue(app: Application) {
    let writer = author("Solo").await;
    let only = book(&writer, "Only One", Genre::Poetry, 2000, 50).await;
    app.visit(&format!("/books/{}", only.id))
        .await
        .press("Delete")
        .accept_dialog()
        .assert_see("No books match.")
        .assert_see("0 books in the catalogue")
        .await;
}

#[laravel::test]
async fn going_back_to_a_deleted_book_and_reloading_shows_not_found(app: Application) {
    let books = catalogue().await;
    app.visit(&format!("/books/{}", books[1].id))
        .await
        .press("Delete")
        .accept_dialog()
        .assert_path_is("/books")
        .back()
        .refresh()
        .assert_title_contains("404")
        .await;
}

#[laravel::test]
async fn a_deleted_author_count_drops(app: Application) {
    let books = catalogue().await;
    app.visit(&format!("/books/{}", books[2].id))
        .await
        .press("Delete")
        .accept_dialog()
        .click("Authors")
        .assert_see("Carl Sagan (1 books)")
        .assert_see("Agatha Christie (2 books)")
        .await;
}
