//! Every answer to a `confirm` and a `prompt`, what a prompt's text does to a folder's name, and the
//! answers that fail.

use crate::support::*;

#[laravel::test]
async fn a_confirm_takes_cancel_and_then_ok(app: Application) {
    let drive = app.swap(Drive::default());

    let page = app
        .visit("/")
        .right_click(&format!("[data-test=file-{PHOTO}]"))
        .assert_dialog_opened("Move “Team photo.jpg” to the trash?")
        .dismiss_dialog()
        .assert_see_in("#files", "Team photo.jpg")
        .assert_see_nothing_in("#toast")
        .await;
    assert!(drive.names(true).is_empty());

    page.right_click(&format!("[data-test=file-{PHOTO}]"))
        .accept_dialog()
        .assert_see_in("#toast", "Moved “Team photo.jpg” to the trash.")
        .assert_dont_see_in("#files", "Team photo.jpg")
        .await;
    assert_eq!(drive.names(true), ["Team photo.jpg"]);
}

#[laravel::test]
async fn accepting_a_prompt_returns_its_default_text(app: Application) {
    let drive = app.swap(Drive::default());

    let page = app
        .visit("/")
        .press("New folder")
        .assert_dialog_opened("Name the new folder:")
        .accept_dialog()
        .assert_see_in("#toast", "Created “Untitled folder”.")
        .assert_see_in("#files", "Untitled folder")
        .await;
    assert_eq!(drive.names(false).last().map(String::as_str), Some("Untitled folder"));

    // The default is taken now, so the server refuses it and the page says so in an alert.
    page.press("New folder").accept_dialog().assert_see_in("#toast", "No folder was created.").assert_count("#files tbody tr", 7).await;
    assert_eq!(drive.names(false).len(), 7);
}

#[laravel::test]
async fn an_empty_answer_isnt_a_dismissal(app: Application) {
    let drive = app.swap(Drive::default());

    // Cancel returns `null`, which asks for nothing. OK on an empty field returns `""`, which the server refuses.
    app.visit("/")
        .press("New folder")
        .dismiss_dialog()
        .assert_see_nothing_in("#toast")
        .press("New folder")
        .accept_prompt("")
        .assert_see_in("#toast", "No folder was created.")
        // The next refusal says the same, so wait for this toast to leave.
        .assert_see_nothing_in("#toast")
        .press("New folder")
        .accept_prompt(" \t ")
        .assert_see_in("#toast", "No folder was created.")
        .assert_count("#files tbody tr", 6)
        .await;

    assert_eq!(drive.names(false).len(), 6);
}

/// Name a new folder `answer`, and check the name that reached the server and the one the row offers to rename.
async fn a_folder_is_named(app: Application, answer: &str) {
    let drive = app.swap(Drive::default());

    let page = app.visit("/").press("New folder").accept_prompt(answer).assert_see_in("#toast", "Created").await;
    assert_eq!(drive.names(false).last().map(String::as_str), Some(answer));

    // The rename prompt offers the name as its default, which OK returns unchanged.
    page.double_click("[data-test=file-7] .label")
        .assert_dialog_opened(&format!("Rename “{answer}” to:"))
        .accept_dialog()
        .assert_see_in("#toast", "The name is the same.")
        .await;
    assert_eq!(page.attribute("[data-test=file-7]", "data-name").await.as_deref(), Some(answer));
}

cases!(a_folder_is_named {
    a_folder_is_named_with_quotes: (r#"Ada's "final" <b>draft</b> \ 100%"#),
    a_folder_is_named_in_other_scripts: ("Résumé 📄 日本語 مرحبا e\u{301}"),
    a_folder_is_named_with_a_line_break: ("Plans\n2027"),
    a_folder_is_named_with_the_longest_name: ("n".repeat(255).as_str()),
});

#[laravel::test]
#[should_panic(expected = "`accept_prompt(\"Photos\")` failed: expected a prompt to type in, but the open dialog is a confirm")]
async fn accept_prompt_fails_on_a_confirm(app: Application) {
    app.visit("/").right_click(&format!("[data-test=file-{PHOTO}]")).accept_prompt("Photos").await;
}

#[laravel::test]
#[should_panic(expected = "`dismiss_dialog()` failed: expected a dialog to answer, but none is open")]
async fn answering_a_dialog_twice_fails(app: Application) {
    app.visit("/").press("New folder").dismiss_dialog().dismiss_dialog().await;
}

#[laravel::test]
#[should_panic(
    expected = "expected a dialog that says `Move “Team photo.jpg” to the trash`, but the open confirm dialog says `Move “Team photo.jpg” to the trash?`"
)]
async fn assert_dialog_opened_compares_the_whole_message(app: Application) {
    app.visit("/").right_click(&format!("[data-test=file-{PHOTO}]")).assert_dialog_opened("Move “Team photo.jpg” to the trash").await;
}
