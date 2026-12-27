//! The product's flows from end to end: rename, trash and restore, bulk actions, a toast that leaves,
//! and two people in one drive.

use crate::support::*;

#[laravel::test]
async fn a_taken_name_is_refused_and_another_is_kept(app: Application) {
    let drive = app.swap(Drive::default());

    let page = app
        .visit("/")
        .click(&format!("[data-test=file-{BUDGET}] .more"))
        .click("Rename")
        .assert_dialog_opened("Rename “Budget.xlsx” to:")
        .accept_prompt("Roadmap.pdf")
        .assert_see_in("#toast", "Nothing was renamed.")
        .assert_see_in(&format!("[data-test=file-{BUDGET}]"), "Budget.xlsx")
        .await;
    assert_eq!(drive.names(false)[1], "Budget.xlsx");

    page.click(&format!("[data-test=file-{BUDGET}] .more"))
        .click("Rename")
        .accept_prompt("  Budget 2027.xlsx  ")
        .assert_see_in("#toast", "Renamed to “Budget 2027.xlsx”.")
        .refresh()
        .assert_see_in(&format!("[data-test=file-{BUDGET}]"), "Budget 2027.xlsx")
        .await;
    assert_eq!(drive.names(false)[1], "Budget 2027.xlsx");
}

#[laravel::test]
async fn a_file_goes_to_the_trash_and_comes_back(app: Application) {
    let drive = app.swap(Drive::default());

    app.visit("/")
        .assert_see_link("Trash (0)")
        .click(&format!("[data-test=file-{MEETING}] .more"))
        .click("Move to trash")
        .accept_dialog()
        .assert_dont_see_in("#files", "Meeting notes.txt")
        .click("Trash")
        .assert_path_is("/trash")
        .assert_see_in("@trashed-5", "Meeting notes.txt")
        .press("Restore")
        .assert_see("Restored “Meeting notes.txt”.")
        .assert_see_in("#trash-state", "The trash is empty.")
        .click("My Drive")
        .assert_see_in(&format!("[data-test=file-{MEETING}]"), "Meeting notes.txt")
        .await;

    assert!(drive.names(true).is_empty());
}

#[laravel::test]
async fn several_rows_are_trashed_with_one_answer(app: Application) {
    let drive = app.swap(Drive::default());

    let page = app
        .visit("/")
        .assert_missing("#bulk")
        .check(("selected", "2"))
        .assert_see_in("#selected-count", "1 selected")
        .check(("selected", "4"))
        .assert_see_in("#selected-count", "2 selected")
        .assert_indeterminate("select-all")
        .press("Trash selected")
        .assert_dialog_opened("Move 2 items to the trash?")
        .dismiss_dialog()
        .assert_checked(("selected", "2"))
        .assert_checked(("selected", "4"))
        .assert_count("#files tbody tr", 6)
        .await;
    assert!(drive.names(true).is_empty());

    page.uncheck(("selected", "2"))
        .press("Trash selected")
        .assert_dialog_opened("Move “Team photo.jpg” to the trash?")
        .dismiss_dialog()
        .check("select-all")
        .assert_see_in("#selected-count", "6 selected")
        .uncheck(("selected", "1"))
        .uncheck(("selected", "6"))
        .press("Trash selected")
        .assert_dialog_opened("Move 4 items to the trash?")
        .accept_dialog()
        .assert_see_in("#toast", "Moved 4 items to the trash.")
        .assert_count("#files tbody tr", 2)
        .assert_missing("#bulk")
        .assert_not_checked("select-all")
        .await;
    assert_eq!(drive.names(false), ["Projects", "Archive"]);
}

#[laravel::test]
async fn a_toast_leaves_after_a_moment(app: Application) {
    let drive = app.swap(Drive::default());

    app.visit("/")
        .assert_missing("#toast")
        .check(("selected", "3"))
        .press("Star selected")
        .assert_see_in("#toast", "Starred “Roadmap.pdf”.")
        .assert_visible("#toast")
        .assert_see_in(&format!("[data-test=file-{ROADMAP}]"), "★")
        // Nothing reloads the page or clicks: the toast empties itself.
        .assert_see_nothing_in("#toast")
        .assert_missing("#toast")
        .assert_dont_see("Starred “Roadmap.pdf”.")
        .assert_see_in(&format!("[data-test=file-{ROADMAP}]"), "★")
        .await;

    assert!(drive.find("Roadmap.pdf").expect("the roadmap exists").starred);
}

#[laravel::test]
async fn the_trash_asks_nothing_once_the_setting_is_off(app: Application) {
    let drive = app.swap(Drive::default());

    app.visit("/")
        .press("Settings")
        .assert_checked("Ask before moving to the trash")
        .uncheck("confirm_trash")
        .select("Density", "Compact")
        .press("Done")
        .assert_missing("#settings")
        .right_click(&format!("[data-test=file-{PHOTO}]"))
        .assert_see_in("#toast", "Moved “Team photo.jpg” to the trash.")
        .assert_attribute("#files", "class", "compact")
        // Deleting forever asks whatever the setting says.
        .keys(&format!("[data-test=file-{ROADMAP}]"), "Shift+Delete")
        .assert_dialog_opened("Delete “Roadmap.pdf” forever?\nYou can’t undo this.")
        .dismiss_dialog()
        .assert_see_in("#files", "Roadmap.pdf")
        .await;

    assert_eq!(drive.names(true), ["Team photo.jpg"]);
    assert!(drive.find("Roadmap.pdf").is_some());
}

#[laravel::test]
async fn two_people_see_each_others_changes_after_a_reload(app: Application) {
    let drive = app.swap(Drive::default());
    let ada = app.visit("/").await;
    let grace = app.visit("/").await;

    // A dialog in one visit doesn't hold up the other.
    ada.double_click("[data-test=file-2] .label").assert_dialog_opened("Rename “Budget.xlsx” to:").await;
    grace
        .press("New folder")
        .accept_prompt("Invoices")
        .assert_see_in("#files", "Invoices")
        .right_click(&format!("[data-test=file-{PHOTO}]"))
        .accept_dialog()
        .assert_dont_see_in("#files", "Team photo.jpg")
        .await;

    // Ada's answer reloads her rows, which brings Grace's changes with it.
    ada.accept_prompt("Budget 2027.xlsx")
        .assert_see_in(&format!("[data-test=file-{BUDGET}]"), "Budget 2027.xlsx")
        .assert_see_in("#files", "Invoices")
        .assert_dont_see_in("#files", "Team photo.jpg")
        .await;

    grace
        .assert_see_in(&format!("[data-test=file-{BUDGET}]"), "Budget.xlsx")
        .refresh()
        .assert_see_in(&format!("[data-test=file-{BUDGET}]"), "Budget 2027.xlsx")
        .assert_see_link("Trash (1)")
        .await;
    assert_eq!(drive.names(false), ["Projects", "Budget 2027.xlsx", "Roadmap.pdf", "Meeting notes.txt", "Archive", "Invoices"]);
}
