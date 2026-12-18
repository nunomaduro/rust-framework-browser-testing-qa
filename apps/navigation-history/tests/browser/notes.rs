use crate::support::*;

#[laravel::test]
async fn there_are_no_notes_at_first(app: Application) {
    app.visit("/notes").await.assert_see("Notes (0)").assert_count("#notes li", 0).await;
}

#[laravel::test]
async fn saving_redirects_to_the_list(app: Application) {
    app.visit("/notes")
        .await
        .fill("text", "Buy milk")
        .press("Save note")
        .assert_path_is("/notes")
        .assert_query_string_has("added", "1")
        .assert_see_in("[role=status]", "Note saved.")
        .assert_see_in("#notes", "Buy milk")
        .assert_value("text", "")
        .await;
}

#[laravel::test]
async fn refreshing_after_saving_doesnt_save_again(app: Application) {
    app.visit("/notes")
        .await
        .fill("text", "Buy milk")
        .press("Save note")
        .refresh()
        .assert_see("Notes (1)")
        .assert_count("#notes li", 1)
        .assert_dont_see("Note saved.")
        .await;
}

#[laravel::test]
async fn back_after_saving_returns_to_the_form(app: Application) {
    app.visit("/notes")
        .await
        .fill("text", "First")
        .press("Save note")
        .fill("text", "Second")
        .press("Save note")
        .assert_query_string_has("added", "2")
        .back()
        .assert_query_string_has("added", "1")
        .refresh()
        .assert_see("Notes (2)")
        .await;
}

/// A rejected note redirects back to the form with the error and the text.
async fn rejects(app: Application, text: &str, message: &str) {
    app.visit("/notes")
        .await
        .fill("text", text)
        .press("Save note")
        .assert_path_is("/notes")
        .assert_query_string_missing("added")
        .assert_see_in("#text-error", message)
        .assert_value("text", text)
        .assert_see("Notes (0)")
        .await;
}

cases!(rejects {
    an_empty_note: ("", "The text field is required."),
    a_long_note: (&"n".repeat(41), "greater than 40 characters"),
});

#[laravel::test]
async fn a_forty_character_note_is_saved(app: Application) {
    app.visit("/notes")
        .await
        .fill("text", &"n".repeat(40))
        .press("Save note")
        .assert_see("Notes (1)")
        .await;
}
