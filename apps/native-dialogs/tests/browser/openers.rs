//! The ways a dialog opens: several from one handler, from a timer, a key, a double click, a form, a
//! link, a page as it loads, a frame, a new tab, and a tab in the background. Then the steps that
//! run into an open dialog.

use std::time::Duration;

use crate::support::*;

const EMPTY: &str = "Everything in the trash will be deleted forever.\nType 2 to delete all 2 items.";

#[laravel::test]
async fn one_handler_asks_twice_and_then_tells(app: Application) {
    let drive = drive_with_trash(&app, &[BUDGET, PHOTO]);

    // Cancel on the second question ends the handler, and nothing tells.
    let page = app
        .visit("/trash")
        .press("Empty trash")
        .assert_dialog_opened("Empty the trash?")
        .accept_dialog()
        .assert_dialog_opened(EMPTY)
        .dismiss_dialog()
        .assert_see_nothing_in("#trash-state")
        .await;
    assert_eq!(drive.names(true).len(), 2);

    page.press("Empty trash")
        .accept_dialog()
        .accept_prompt("2")
        .assert_see_in("#trash-state", "The trash is empty.")
        .assert_not_present("#trash")
        .await;
    assert!(drive.names(true).is_empty());
    assert_eq!(drive.names(false).len(), 4);
}

#[laravel::test]
async fn an_alert_closes_by_itself_and_no_step_sees_it(app: Application) {
    let drive = drive_with_trash(&app, &[BUDGET, PHOTO]);

    // The wrong count ends in an alert, and the handler writes its result only after the alert closes.
    let page = app
        .visit("/trash")
        .press("Empty trash")
        .accept_dialog()
        .accept_prompt("two")
        .assert_see_in("#trash-state", "Nothing was deleted.")
        .await;
    assert_eq!(drive.names(true).len(), 2);

    let (message, _) = failure(page.assert_dialog_opened("“two” isn’t 2.")).await.expect("an alert isn't a dialog to assert");
    assert_eq!(
        message,
        "the browser step `assert_dialog_opened(\"“two” isn’t 2.\")` failed: expected a dialog that says `“two” isn’t 2.`, but none is open"
    );
}

#[laravel::test]
async fn a_dialog_from_a_timer_is_waited_for(app: Application) {
    app.swap(Drive::default());

    app.visit("/")
        .press("Sync now")
        .assert_dialog_opened("“Budget.xlsx” changed on another device. Keep your copy?")
        .dismiss_dialog()
        .assert_see_in("#sync-status", "Took the newer copy of “Budget.xlsx”.")
        .press("Sync now")
        .accept_dialog()
        .assert_see_in("#sync-status", "Kept your copy of “Budget.xlsx”.")
        .await;
}

#[laravel::test]
async fn keys_on_a_row_ask_before_they_rename_and_delete(app: Application) {
    let drive = app.swap(Drive::default());

    app.visit("/")
        .keys(&format!("[data-test=file-{MEETING}]"), "F2")
        .assert_dialog_opened("Rename “Meeting notes.txt” to:")
        .accept_prompt("Minutes.txt")
        .assert_see_in("#toast", "Renamed to “Minutes.txt”.")
        .assert_see_in(&format!("[data-test=file-{MEETING}]"), "Minutes.txt")
        // A chord asks the sterner question, whose message has two lines.
        .keys(&format!("[data-test=file-{ROADMAP}]"), "Shift+Delete")
        .assert_dialog_opened("Delete “Roadmap.pdf” forever?\nYou can’t undo this.")
        .accept_dialog()
        .assert_see_in("#toast", "Deleted “Roadmap.pdf” forever.")
        .keys(&format!("[data-test=file-{BUDGET}]"), "Delete")
        .assert_dialog_opened("Move “Budget.xlsx” to the trash?")
        .accept_dialog()
        .assert_count("#files tbody tr", 4)
        .await;

    assert_eq!(drive.names(true), ["Budget.xlsx"]);
    assert_eq!(drive.names(false), ["Projects", "Team photo.jpg", "Minutes.txt", "Archive"]);
}

#[laravel::test]
async fn a_double_click_on_a_name_renames_it(app: Application) {
    let drive = app.swap(Drive::default());

    let page = app
        .visit("/")
        .double_click("[data-test=file-2] .label")
        .assert_dialog_opened("Rename “Budget.xlsx” to:")
        .dismiss_dialog()
        .assert_see_nothing_in("#toast")
        .double_click("[data-test=file-2] .label")
        .accept_prompt("Budget 2027.xlsx")
        .assert_see_in(&format!("[data-test=file-{BUDGET}]"), "Budget 2027.xlsx")
        .assert_dont_see("Budget.xlsx")
        .await;
    assert_eq!(drive.names(false)[1], "Budget 2027.xlsx");

    // Each click of the pair is a click of its own, so one on the name alone asks nothing.
    page.click("[data-test=file-2] .label").assert_see("My Drive").await;
}

#[laravel::test]
async fn a_form_submits_only_after_ok(app: Application) {
    let drive = drive_with_trash(&app, &[BUDGET, PHOTO]);

    let page = app
        .visit("/trash")
        .press("[data-test=trashed-4] form[data-name] button")
        .assert_dialog_opened("Delete “Team photo.jpg” forever?")
        .dismiss_dialog()
        .assert_see_in("#trash", "Team photo.jpg")
        .assert_dont_see("forever.")
        .await;
    assert_eq!(drive.names(true).len(), 2);

    // Enter on the button submits the form too.
    page.keys("[data-test=trashed-4] form[data-name] button", "Enter")
        .assert_dialog_opened("Delete “Team photo.jpg” forever?")
        .accept_dialog()
        .assert_see("Deleted “Team photo.jpg” forever.")
        .assert_dont_see_in("#trash", "Team photo.jpg")
        .assert_path_is("/trash")
        .await;
    assert_eq!(drive.names(true), ["Budget.xlsx"]);
}

#[laravel::test]
async fn a_guarded_link_is_followed_only_after_ok(app: Application) {
    app.visit("/help")
        .click("Sign out")
        .assert_dialog_opened("Sign out of Drive?")
        .dismiss_dialog()
        .assert_path_is("/help")
        .click("How do I share a file?")
        .assert_see("add people by their email address")
        .click("Sign out")
        .accept_dialog()
        .assert_path_is("/signed-out")
        .assert_see("You're signed out")
        .back()
        .assert_path_is("/help")
        .await;
}

#[laravel::test]
async fn a_page_that_asks_as_it_loads_is_answered_after_the_visit(app: Application) {
    let drive = drive_with_trash(&app, &[BUDGET]);

    // The visit, the reload, and the page that `navigate` opens each end at the dialog.
    app.visit("/files/2/notes")
        .assert_dialog_opened("“Budget.xlsx” is in the trash. Restore it to edit its notes?")
        .dismiss_dialog()
        .assert_see("In the trash, so its notes can’t change.")
        .assert_disabled("Save notes")
        .refresh()
        .assert_dialog_opened("“Budget.xlsx” is in the trash. Restore it to edit its notes?")
        .dismiss_dialog()
        .navigate("/help")
        .navigate("/files/2/notes")
        .assert_dialog_opened("“Budget.xlsx” is in the trash. Restore it to edit its notes?")
        .accept_dialog()
        .assert_see("Restored from the trash.")
        .fill("notes", "Due on Friday")
        .press("Save notes")
        .assert_see_in("#toast", "Notes saved.")
        .await;

    let budget = drive.find("Budget.xlsx").expect("the budget exists");
    assert_eq!((budget.trashed, budget.notes.as_str()), (false, "Due on Friday"));
}

#[laravel::test]
async fn a_frame_asks_inside_a_modal_dialog(app: Application) {
    app.swap(Drive::default());
    let preview_name = "document.querySelector('#preview').contentDocument.querySelector('#preview-name')?.textContent";
    let report = "document.querySelector('#preview').contentDocument.querySelector('#report').click()";
    let reported = "document.querySelector('#preview').contentDocument.querySelector('#reported').textContent";

    app.visit("/")
        .click(&format!("[data-test=file-{ROADMAP}] .more"))
        .click("Details")
        .assert_see_in("#details", "Roadmap.pdf")
        .assert_script(preview_name, "Roadmap.pdf")
        .execute(report)
        .assert_dialog_opened("What’s wrong with this preview?")
        .accept_prompt("It's blank")
        .assert_script(reported, "Reported: It's blank")
        .execute(report)
        .assert_dialog_opened("What’s wrong with this preview?")
        .dismiss_dialog()
        .assert_script(reported, "No report sent.")
        .assert_visible("#details")
        .await;
}

#[laravel::test]
async fn a_tab_that_a_click_opened_asks_as_it_loads(app: Application) {
    app.swap(Drive::default());

    // Leaving with unsaved notes keeps them as a draft, which the page offers to restore when it opens again.
    app.visit("/files/5/notes")
        .fill("notes", "Ask Grace")
        .click("Back to Drive")
        .assert_path_is("/")
        .click(&format!("[data-test=file-{MEETING}] .more"))
        .click("Notes")
        .assert_dialog_opened("Restore your unsaved notes for “Meeting notes.txt”?")
        .assert_tab_count(2)
        .accept_dialog()
        .assert_path_is("/files/5/notes")
        .assert_value("notes", "Ask Grace")
        .assert_see("Unsaved changes.")
        .switch_to_tab(0)
        .assert_path_is("/")
        .assert_missing("#menu-5")
        .await;
}

#[laravel::test]
async fn a_dialog_in_a_background_tab_waits_while_another_tab_works(app: Application) {
    let drive = app.swap(Drive::default());

    app.visit("/")
        .click(&format!("[data-test=file-{BUDGET}] .more"))
        .click("Notes")
        .assert_path_is("/files/2/notes")
        .switch_to_tab(0)
        .press("Sync now")
        .switch_to_tab(1)
        .fill("notes", "Due on Friday")
        .press("Save notes")
        .assert_see_in("#toast", "Notes saved.")
        // The toast outlasts the timer of the sync, so the first tab is asking by now.
        .assert_see_nothing_in("#toast")
        .assert_see("All changes saved.")
        .switch_to_tab(0)
        .assert_dialog_opened("“Budget.xlsx” changed on another device. Keep your copy?")
        .accept_dialog()
        .assert_see_in("#sync-status", "Kept your copy of “Budget.xlsx”.")
        // A tab can be left with its dialog open, and answered on the way back.
        .right_click(&format!("[data-test=file-{PHOTO}]"))
        .switch_to_tab(1)
        .fill("notes", "Due on Monday")
        .press("Save notes")
        .assert_see_in("#toast", "Notes saved.")
        .switch_to_tab(0)
        .assert_dialog_opened("Move “Team photo.jpg” to the trash?")
        .dismiss_dialog()
        .assert_see_in("#files", "Team photo.jpg")
        .await;

    assert_eq!(drive.find("Budget.xlsx").map(|file| file.notes).as_deref(), Some("Due on Monday"));
    assert!(drive.names(true).is_empty());
}

#[laravel::test]
async fn steps_fail_at_once_while_a_confirm_is_open(app: Application) {
    app.swap(Drive::default());
    let blocked = "failed: a JavaScript confirm dialog is blocking the page: \"Delete “Roadmap.pdf” forever?\\nYou can’t undo this.\". Answer it with `accept_dialog()` or `dismiss_dialog()`, or `accept_prompt(text)` for a prompt";

    let page = app.visit("/").keys(&format!("[data-test=file-{ROADMAP}]"), "Shift+Delete").await;
    for (step, failed) in [
        ("click(\"Help\")", failure(page.click("Help")).await),
        ("fill(\"search\", \"road\")", failure(page.fill("search", "road")).await),
        ("assert_see(\"My Drive\")", failure(page.assert_see("My Drive")).await),
        ("assert_dont_see(\"Nothing here\")", failure(page.assert_dont_see("Nothing here")).await),
    ] {
        let (message, took) = failed.expect("a step behind a dialog fails");
        assert_eq!(message, format!("the browser step `{step}` {blocked}"));
        assert!(took < Duration::from_secs(1), "`{step}` took {took:?}");
    }

    // None of them answered the dialog or reached the page.
    page.assert_dialog_opened("Delete “Roadmap.pdf” forever?\nYou can’t undo this.")
        .dismiss_dialog()
        .assert_path_is("/")
        .assert_value("search", "")
        .assert_see_in("#files", "Roadmap.pdf")
        .await;
}

#[laravel::test]
async fn a_script_that_opens_a_dialog_leaves_it_to_the_next_step(app: Application) {
    let drive = app.swap(Drive::default());

    app.visit("/")
        .execute("document.querySelector('#new-folder').click()")
        .assert_dialog_opened("Name the new folder:")
        .accept_prompt("Invoices")
        .assert_see_in("#files", "Invoices")
        .await;

    assert_eq!(drive.names(false).last().map(String::as_str), Some("Invoices"));
}

/// Choosing takes the focus from the search box, whose `change` event asks first.
#[laravel::test]
async fn leaving_a_field_that_asks_leaves_its_dialog_to_the_next_step(app: Application) {
    app.swap(Drive::default());

    app.visit("/")
        .execute("document.querySelector('#search').addEventListener('change', () => confirm('Keep this search?'))")
        .type_in_slowly("search", "road")
        .select("sort", "size")
        .assert_dialog_opened("Keep this search?")
        .accept_dialog()
        .assert_value("search", "road")
        .await;
}

#[laravel::test]
async fn reading_the_page_fails_at_once_while_a_prompt_is_open(app: Application) {
    app.swap(Drive::default());
    let blocked = "failed: a JavaScript prompt dialog is blocking the page: \"Name the new folder:\". Answer it with";

    let page = app.visit("/").press("New folder").await;

    let (message, took) = failure(page.text("#files")).await.expect("`text` can't read behind a dialog");
    assert!(message.starts_with(&format!("the browser step `text(\"#files\")` {blocked}")), "{message}");
    assert!(took < Duration::from_secs(1), "`text` took {took:?}");

    let (message, took) =
        failure(page.script::<u32>("document.querySelectorAll('tbody tr').length")).await.expect("`script` can't run behind a dialog");
    assert!(message.contains(blocked), "{message}");
    assert!(took < Duration::from_secs(1), "`script` took {took:?}");

    page.accept_prompt("Invoices").assert_see_in("#files", "Invoices").await;
    assert_eq!(page.script::<u32>("document.querySelectorAll('tbody tr').length").await, 7);
}

#[laravel::test]
async fn a_key_held_for_a_click_is_released_behind_the_dialog(app: Application) {
    let drive = app.swap(Drive::default());

    // Shift is let go while the dialog is open, so the click after it is a plain one.
    app.visit("/")
        .click(&format!("[data-test=file-{ROADMAP}] .more"))
        .with_key_down("Shift", |page| page.click("Move to trash"))
        .assert_dialog_opened("Delete “Roadmap.pdf” forever?\nYou can’t undo this.")
        .accept_dialog()
        .assert_see_in("#toast", "Deleted “Roadmap.pdf” forever.")
        .click(&format!("[data-test=file-{BUDGET}] .more"))
        .click("Move to trash")
        .assert_dialog_opened("Move “Budget.xlsx” to the trash?")
        .accept_dialog()
        .assert_see_in("#toast", "Moved “Budget.xlsx” to the trash.")
        .fill("search", "team")
        .assert_value("search", "team")
        .await;

    assert_eq!(drive.names(true), ["Budget.xlsx"]);
    assert!(drive.find("Roadmap.pdf").is_none());
}
