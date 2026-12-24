//! Copy, cut, and paste on cells and ranges, with the keyboard and from the menu.

use crate::support::*;

const CLIPBOARD: &str = "navigator.clipboard.readText()";

#[laravel::test]
async fn a_cell_is_copied_and_pasted_with_the_keyboard(app: Application) {
    let ledger = ledger(&app);

    app.visit("/")
        .click("B2")
        .execute("forget()")
        .keys(":focus", "ControlOrMeta+c")
        .assert_script(CLIPBOARD, "1200")
        .click("B7")
        .keys(":focus", "ControlOrMeta+v")
        .assert_script(&cell("B7"), "1,200")
        .assert_script("loggedOn('copy', 'cut', 'paste')", ["copy on B2", "paste on B7"])
        // One copied value fills every selected cell.
        .drag("C7", "D8")
        .keys(":focus", "ControlOrMeta+v")
        .assert_script(&cell("D8"), "1,200")
        .assert_see_in("#sum", "Sum: 4,800")
        .assert_see_in("#save-state", SAVED)
        .await;

    assert_eq!(ledger.saved().sheet.rows[7], ["", "", "1200", "1200", ""]);
}

/// A range is copied as lines of values with tabs between them, and a formula as what it shows.
#[laravel::test]
async fn a_range_is_copied_as_tab_separated_lines(app: Application) {
    ledger(&app);

    app.visit("/")
        .drag("C2", "E3")
        .keys(":focus", "Control+c")
        .assert_script(CLIPBOARD, "1200\t1250\t3650\n295\t340\t945")
        .assert_count("#grid td.copied", 6)
        .click("A7")
        .keys(":focus", "Control+v")
        .assert_see_in("#selection", "A7:C8")
        .assert_script(&typed("C7"), "3650")
        .assert_script(&cell("B8"), "340")
        .keys(":focus", "Escape")
        .assert_count("#grid td.copied", 0)
        .await;
}

#[laravel::test]
async fn a_cut_empties_the_cells_and_undo_brings_them_back(app: Application) {
    ledger(&app);

    app.visit("/")
        .click("B4")
        .with_key_down("Shift", |page| page.keys(":focus", ["ArrowRight", "ArrowRight"]))
        .keys(":focus", "ControlOrMeta+x")
        .assert_script(CLIPBOARD, "89\t120\t75")
        .assert_script(&cell("E4"), "0")
        .assert_script(&cell("C4"), "")
        .keys("B8", "ControlOrMeta+v")
        .assert_script(&cell("E6"), "5,020")
        .assert_script(&cell("D8"), "75")
        .keys(":focus", ["ControlOrMeta+z", "ControlOrMeta+z"])
        .assert_script(&cell("E4"), "284")
        .assert_script(&cell("D8"), "")
        .await;
}

/// The lines end as Windows ends them, and the last one has an end of its own.
#[laravel::test]
async fn pasted_text_of_several_lines_fills_a_block_and_adds_rows(app: Application) {
    let ledger = ledger(&app);

    app.visit("/")
        .execute("navigator.clipboard.writeText('Gym\\t30\\r\\nGifts\\t\\t60\\r\\nSavings\\t200\\t200\\t200\\r\\n')")
        .keys("A7", "ControlOrMeta+v")
        .assert_count("#grid tbody tr", 9)
        .assert_see_in("#selection", "A7:B9")
        .assert_script(&cell("A9"), "Savings")
        .assert_script(&cell("D9"), "200")
        .assert_script(&cell("B8"), "")
        .assert_see_in("#save-state", SAVED)
        .await;

    let sheet = ledger.saved().sheet.clone();
    assert_eq!(sheet.rows[6], ["Gym", "30", "", "", ""]);
    assert_eq!(sheet.rows[7], ["Gifts", "", "60", "", ""]);
    assert_eq!(sheet.rows[8], ["Savings", "200", "200", "200", ""]);
}

/// The editor is a text field, so the browser copies and pastes there itself, and a line break becomes a space.
#[laravel::test]
async fn the_editor_copies_and_pastes_its_own_text(app: Application) {
    ledger(&app);

    app.visit("/")
        .keys("A3", "F2")
        .keys("#editor", ["Shift+Home", "ControlOrMeta+c", "Escape"])
        .assert_script(CLIPBOARD, "Groceries")
        .keys("A7", "F2")
        .keys("#editor", ["ControlOrMeta+v", " ", "ControlOrMeta+v"])
        .assert_value("#editor", "Groceries Groceries")
        .keys("#editor", ["ControlOrMeta+a", "ControlOrMeta+x"])
        .assert_value("#editor", "")
        .execute("navigator.clipboard.writeText('Food\\nand drink')")
        .keys("#editor", ["ControlOrMeta+v", "Enter"])
        .assert_script(&cell("A7"), "Food and drink")
        .assert_script(&cell("A3"), "Groceries")
        .await;
}

#[laravel::test]
async fn the_menu_cuts_copies_and_pastes(app: Application) {
    ledger(&app);

    app.visit("/")
        .right_click("A5")
        .press("Copy")
        .assert_script(CLIPBOARD, "Utilities")
        .assert_missing("#menu")
        .right_click("A7")
        .press("Paste")
        .assert_script(&cell("A7"), "Utilities")
        .right_click("A5")
        .press("Cut")
        .assert_script(&cell("A5"), "")
        .assert_focused("A5")
        .await;
}

/// Visits share the clipboard, as windows on one computer do.
#[laravel::test]
async fn one_person_copies_and_another_pastes(app: Application) {
    ledger(&app);
    let ada = app.visit("/").await;
    let grace = app.visit("/").await;

    ada.drag("A2", "D2").keys(":focus", "ControlOrMeta+c").assert_count("#grid td.copied", 4).await;
    grace
        .keys("A7", "ControlOrMeta+v")
        .assert_script(&cell("D7"), "1,250")
        .assert_see_in("#selection", "A7:D7")
        .assert_see_in("#save-state", SAVED)
        .await;

    // Ada's page has the sheet as it was until she loads it again.
    ada.assert_script(&cell("A7"), "").refresh().assert_script(&cell("A7"), "Rent").await;
}
