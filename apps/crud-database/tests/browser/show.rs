use crate::support::*;

#[laravel::test]
async fn a_book_page_shows_its_details(app: Application) {
    let books = catalogue().await;

    app.visit(&format!("/books/{}", books[0].id))
        .await
        .assert_title("Murder on the Orient Express")
        .assert_see_in("#author", "Agatha Christie")
        .assert_see_in("#genre", "mystery")
        .assert_see_in("#year", "1934")
        .assert_see_in("#pages", "256")
        .assert_see_in("#availability", "Available")
        .assert_see_link("Edit")
        .assert_button_enabled("Lend")
        .await;
}

async fn missing(app: Application, path: &str) {
    catalogue().await;

    app.visit(path).await.assert_title_contains("404").assert_dont_see("Agatha Christie").await;
}

cases!(missing {
    an_unknown_book_is_not_found: ("/books/999999"),
    a_book_id_that_is_not_a_number_is_not_found: ("/books/cosmos"),
    a_negative_book_id_is_not_found: ("/books/-1"),
    editing_an_unknown_book_is_not_found: ("/books/999999/edit"),
});

#[laravel::test]
async fn lending_marks_the_book_lent_out(app: Application) {
    let books = catalogue().await;

    app.visit(&format!("/books/{}", books[2].id))
        .await
        .press("Lend")
        .assert_path_is(&format!("/books/{}", books[2].id))
        .assert_see_in("[role=status]", "Lent out.")
        .assert_see_in("#availability", "Lent out")
        .assert_button_enabled("Return")
        .await;

    assert!(!Book::find(books[2].id).await.unwrap().unwrap().available);
}

#[laravel::test]
async fn returning_marks_the_book_available_again(app: Application) {
    let books = catalogue().await;

    app.visit(&format!("/books/{}", books[2].id))
        .await
        .press("Lend")
        .assert_see_in("#availability", "Lent out")
        .press("Return")
        .assert_see_in("[role=status]", "Returned.")
        .assert_see_in("#availability", "Available")
        .await;
}

/// Each press toggles the book: an odd number of presses leaves it lent out.
async fn toggles(app: Application, presses: usize) {
    let books = catalogue().await;
    let mut page = app.visit(&format!("/books/{}", books[3].id)).await;

    for press in 0..presses {
        let label = if press % 2 == 0 { "Lend" } else { "Return" };
        page = page.press(label).await;
    }

    let expected = if presses % 2 == 1 { "Lent out" } else { "Available" };
    page.assert_see_in("#availability", expected).await;
}

cases!(toggles {
    lending_twice_returns_it: (2),
    lending_three_times_lends_it: (3),
    lending_four_times_returns_it: (4),
});

#[laravel::test]
async fn a_lent_book_shows_as_lent_in_the_catalogue(app: Application) {
    let books = catalogue().await;

    app.visit(&format!("/books/{}", books[4].id))
        .await
        .press("Lend")
        .click("Books")
        .assert_see_in(&format!("@book-{}", books[4].id), "Lent out")
        .assert_see_in(&format!("@book-{}", books[5].id), "Available")
        .await;
}

#[laravel::test]
async fn the_edit_link_opens_the_form(app: Application) {
    let books = catalogue().await;

    app.visit(&format!("/books/{}", books[1].id))
        .await
        .click("Edit")
        .assert_path_is(&format!("/books/{}/edit", books[1].id))
        .assert_title("Edit And Then There Were None")
        .await;
}
