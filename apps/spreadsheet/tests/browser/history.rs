//! Undo and redo, cancelling an edit, saving, and the shortcuts that belong to the browser.

use crate::support::*;

#[laravel::test]
async fn control_z_undoes_and_control_shift_z_and_control_y_redo(app: Application) {
    let ledger = app.swap(Ledger::default());

    app.visit("/")
        .assert_button_disabled("Undo")
        .keys("B7", ["5", "Enter", "6", "Enter"])
        .assert_script("document.getElementById('B8').textContent", "6")
        .assert_button_enabled("Undo")
        .assert_button_disabled("Redo")
        .keys(":focus", "Control+z")
        .assert_script("document.getElementById('B8').textContent", "")
        .assert_script("document.getElementById('B7').textContent", "5")
        .keys(":focus", "Control+z")
        .assert_script("document.getElementById('B7').textContent", "")
        .assert_button_disabled("Undo")
        // Nothing is left to undo, so a third one changes nothing.
        .keys(":focus", ["Control+z", "Control+Shift+z"])
        .assert_script("document.getElementById('B7').textContent", "5")
        .assert_script("document.getElementById('B8').textContent", "")
        .keys(":focus", "Control+y")
        .assert_script("document.getElementById('B8').textContent", "6")
        .assert_button_disabled("Redo")
        .assert_script(
            "prevented('keydown').filter((event) => /Key[ZY]/.test(event))",
            [
                "keydown z KeyZ 0 ctrl",
                "keydown z KeyZ 0 ctrl",
                "keydown z KeyZ 0 ctrl",
                "keydown Z KeyZ 0 ctrl+shift",
                "keydown y KeyY 0 ctrl",
            ],
        )
        .assert_see_in("#save-state", SAVED)
        .await;

    let sheet = ledger.saved().sheet.clone();
    assert_eq!((sheet.cell("B7"), sheet.cell("B8")), ("5", "6"));
}

#[laravel::test]
async fn the_buttons_undo_and_redo_a_deleted_range(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .drag("B2", "C3")
        .keys(":focus", "Delete")
        .assert_script("document.getElementById('E2').textContent", "1,250")
        .assert_script("document.getElementById('B6').textContent", "229")
        .press("Undo")
        .assert_script("document.getElementById('B6').textContent", "1,739")
        .assert_focused("B2")
        .press("Redo")
        .assert_script("document.getElementById('C6').textContent", "275")
        .click("D5")
        .keys(":focus", "Backspace")
        .assert_script("document.getElementById('D6').textContent", "1,665")
        .await;
}

/// In the editor, Control and Z belong to the text field, which takes back the last character.
#[laravel::test]
async fn control_z_in_the_editor_undoes_typing_and_not_the_sheet(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("B7", ["5", "Enter"])
        .keys("B8", ["1", "2", "ControlOrMeta+z"])
        .assert_value("#editor", "1")
        .assert_script("document.getElementById('B7').textContent", "5")
        .keys("#editor", ["ControlOrMeta+Shift+z", "Enter"])
        .assert_script("document.getElementById('B8').textContent", "12")
        .await;
}

#[laravel::test]
async fn escape_cancels_an_edit(app: Application) {
    let ledger = app.swap(Ledger::default());

    app.visit("/")
        .double_click("B2")
        .type_in_every("#editor", "000", 5.milliseconds())
        .assert_script("document.getElementById('B6').textContent", "1,200,539")
        .keys("#editor", "Escape")
        .assert_missing("#editor")
        .assert_script("document.getElementById('B2').textContent", "1,200")
        .assert_script("document.getElementById('B6').textContent", "1,739")
        .assert_focused("B2")
        .assert_button_disabled("Undo")
        // With the list of categories open, the first Escape closes the list.
        .keys("A2", ["F2", "Backspace"])
        .assert_visible("#suggestions")
        .keys("#editor", "Escape")
        .assert_missing("#suggestions")
        .assert_focused("#editor")
        .keys("#editor", "Escape")
        .assert_script("document.getElementById('A2').textContent", "Rent")
        .assert_see_in("#save-state", SAVED)
        .wait_for_network_idle()
        .await;

    assert_eq!(ledger.saved().saves, 0);
}

#[laravel::test]
async fn control_s_saves_at_once_and_the_browser_gets_no_save_shortcut(app: Application) {
    let ledger = app.swap(Ledger::default());

    let page = app
        .visit("/")
        .uncheck("Autosave")
        .keys("B7", ["9", "Enter"])
        .assert_see_in("#save-state", "Unsaved changes")
        .wait_for_network_idle()
        .await;
    assert_eq!(ledger.saved().saves, 0);

    page.execute("forget()")
        .keys(":focus", "Control+s")
        .assert_see_in("#save-state", SAVED)
        .assert_script("prevented('keydown')", ["keydown s KeyS 0 ctrl"])
        .await;
    assert_eq!(ledger.saved().saves, 1);
    assert_eq!(ledger.saved().sheet.cell("B7"), "9");

    // From the editor, the shortcut saves the cell first.
    page.keys("B8", ["4", "ControlOrMeta+s"])
        .assert_missing("#editor")
        .assert_see_in("#save-state", SAVED)
        .await;
    assert_eq!(ledger.saved().saves, 2);
    assert_eq!(ledger.saved().sheet.cell("B8"), "4");

    // And from a field outside the grid.
    page.fill("Monthly limit", "2500")
        .assert_see_in("#save-state", "Unsaved changes")
        .keys("limit", "Control+s")
        .assert_see_in("#save-state", SAVED)
        .await;
    let saved = ledger.saved();
    assert_eq!((saved.saves, saved.sheet.limit), (3, 2500));
}

/// The page leaves these keys to the browser, and the test's browser does nothing with them: no
/// reload, no closed tab, no new tab, and no step back.
#[laravel::test]
async fn the_browsers_own_shortcuts_reach_the_page_and_do_nothing(app: Application) {
    app.swap(Ledger::default());

    app.visit("/shortcuts")
        .click("Back to the budget")
        .keys("B7", "8")
        .execute("window.stayed = true")
        .keys("#editor", ["F5", "Control+r", "Control+Shift+r", "Control+w", "Control+t", "Control+n", "Alt+ArrowLeft", "Control+l", "F11"])
        .assert_script("window.stayed", true)
        .assert_path_is("/")
        .assert_tab_count(1)
        .assert_focused("#editor")
        .assert_value("#editor", "8")
        .assert_script("logged('keydown').filter((event) => /F5|KeyR|KeyW|KeyT|KeyN|ArrowLeft|KeyL|F11/.test(event)).length", 9)
        .assert_script("prevented()", Vec::<String>::new())
        .await;
}
