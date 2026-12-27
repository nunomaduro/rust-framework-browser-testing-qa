//! The browser's warning before unsaved notes are lost, which the framework accepts. The page keeps
//! the notes as a draft when it warns, so the draft shows that it did.

use crate::support::*;

const NOTES: &str = "/files/5/notes";
const RESTORE: &str = "Restore your unsaved notes for “Meeting notes.txt”?";

#[laravel::test]
async fn a_link_leaves_unsaved_notes(app: Application) {
    app.visit("/help").navigate(NOTES).fill("notes", "Ask Grace").assert_see("Unsaved changes.").await
        .click("Back to Drive")
        .assert_path_is("/")
        // The link in the details dialog opens the notes in this tab, and the page asks before the click's step ends.
        .click(&format!("[data-test=file-{MEETING}] .more"))
        .click("Details")
        .click("Open notes")
        .assert_dialog_opened(RESTORE)
        .accept_dialog()
        .assert_path_is(NOTES)
        .assert_value("notes", "Ask Grace")
        .assert_see("Unsaved changes.")
        .await;
}

#[laravel::test]
async fn navigate_leaves_unsaved_notes(app: Application) {
    // Cancel throws the draft away, so the next visit has nothing to ask.
    app.visit("/help").navigate(NOTES).fill("notes", "Ask Grace").assert_see("Unsaved changes.").await
        .navigate("/trash")
        .assert_path_is("/trash")
        .navigate(NOTES)
        .assert_dialog_opened(RESTORE)
        .dismiss_dialog()
        .assert_value("notes", "")
        .assert_see("All changes saved.")
        .refresh()
        .assert_see("All changes saved.")
        .await;
}

#[laravel::test]
async fn back_leaves_unsaved_notes(app: Application) {
    app.visit("/help").navigate(NOTES).fill("notes", "Ask Grace").assert_see("Unsaved changes.").await
        .back()
        .assert_path_is("/help")
        .assert_see("How do I rename a file?")
        .forward()
        .assert_dialog_opened(RESTORE)
        .accept_dialog()
        .assert_value("notes", "Ask Grace")
        .await;
}

#[laravel::test]
async fn refresh_leaves_unsaved_notes_and_the_new_page_asks_at_once(app: Application) {
    app.visit("/help").navigate(NOTES).fill("notes", "Ask Grace").assert_see("Unsaved changes.").await
        .refresh()
        .assert_dialog_opened(RESTORE)
        .accept_dialog()
        .assert_path_is(NOTES)
        .assert_value("notes", "Ask Grace")
        .await;
}

#[laravel::test]
async fn closing_a_tab_leaves_unsaved_notes(app: Application) {
    app.swap(Drive::default());

    app.visit("/")
        .click(&format!("[data-test=file-{MEETING}] .more"))
        .click("Notes")
        .assert_tab_count(2)
        .fill("notes", "Ask Grace")
        .press("Close")
        .assert_tab_count(1)
        .assert_path_is("/")
        .navigate(NOTES)
        .assert_dialog_opened(RESTORE)
        .accept_dialog()
        .assert_value("notes", "Ask Grace")
        .await;
}

#[laravel::test]
async fn saved_notes_leave_no_draft(app: Application) {
    let drive = app.swap(Drive::default());

    app.visit("/help").navigate(NOTES).fill("notes", "Ask Grace").assert_see("Unsaved changes.").await
        .press("Save notes")
        .assert_see("All changes saved.")
        .click("Back to Drive")
        .assert_path_is("/")
        .back()
        .assert_path_is(NOTES)
        .assert_value("notes", "Ask Grace")
        .assert_see("All changes saved.")
        .await;

    assert_eq!(drive.find("Meeting notes.txt").map(|file| file.notes).as_deref(), Some("Ask Grace"));
}
