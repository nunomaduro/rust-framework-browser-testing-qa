//! Typing key by key into editors that react to each key, next to `fill`, `append`, and `clear`.

use crate::support::*;

/// Record what the month's total and the row's total show each time the month's total changes.
const WATCH_TOTALS: &str = "window.totals = [];
    new MutationObserver(() => totals.push(`${B6.textContent} ${E4.textContent}`)).observe(B6, { childList: true, characterData: true, subtree: true })";

#[laravel::test]
async fn each_key_typed_slowly_recalculates_the_totals(app: Application) {
    let ledger = app.swap(Ledger::default());

    app.visit("/")
        .keys("B4", "F2")
        .clear("#editor")
        .assert_script("document.getElementById('B6').textContent", "1,650")
        .execute(WATCH_TOTALS)
        .type_in_slowly("#editor", "450")
        .assert_script("totals", ["1,654 199", "1,695 240", "2,100 645"])
        // Nothing is saved until the cell is.
        .assert_see_in("#save-state", SAVED)
        .type_in_slowly("#editor", "\n")
        .assert_focused("B5")
        .assert_see_in("#save-state", SAVED)
        .await;

    let saved = ledger.saved();
    assert_eq!((saved.sheet.cell("B4"), saved.saves), ("450", 1));
}

#[laravel::test]
async fn each_key_typed_asks_for_suggestions_and_fill_asks_once(app: Application) {
    let ledger = app.swap(Ledger::default());

    let page = app
        .visit("/")
        .keys("A7", "F2")
        .type_in_every("#editor", "Gro", 20.milliseconds())
        .assert_count("#suggestions [role=option]", 1)
        .assert_see_in("#suggestions", "Groceries")
        .await;
    // The requests can pass each other on their way.
    let mut searches = std::mem::take(&mut ledger.saved().searches);
    searches.sort();
    assert_eq!(searches, ["G", "Gr", "Gro"]);

    page.fill("#editor", "in")
        .assert_count("#suggestions [role=option]", 2)
        .assert_see_in("#suggestions", "Internet")
        .keys("#editor", ["ArrowDown", "ArrowDown", "Enter"])
        .assert_script("document.getElementById('A7').textContent", "Internet")
        .assert_focused("A8")
        .await;
    assert_eq!(ledger.saved().searches, ["in"]);
}

/// The step types into whatever has the focus after each key: a Tab saves the cell and moves right,
/// the next character opens the editor again on that cell, and Enter returns to the row's first column.
#[laravel::test]
async fn tabs_and_newlines_typed_slowly_fill_a_table(app: Application) {
    let ledger = app.swap(Ledger::default());

    app.visit("/")
        .keys("A7", "F2")
        .type_in_every("#editor", "Gym\t30\t30\t35\nGifts\t\t60\n", 5.milliseconds())
        .assert_missing("#editor")
        .assert_focused("A8")
        .assert_script("document.getElementById('D7').textContent", "35")
        .assert_see_in("#save-state", SAVED)
        .await;

    let sheet = ledger.saved().sheet.clone();
    assert_eq!(sheet.rows[6], ["Gym", "30", "30", "35", ""]);
    assert_eq!(sheet.rows[7], ["Gifts", "", "60", "", ""]);
}

/// The editor writes a formula in capitals as it's typed. `fill` inserts the whole text at once, where
/// typing sends a key and an input for each character.
#[laravel::test]
async fn fill_gives_the_editor_its_text_at_once_and_typing_key_by_key(app: Application) {
    let ledger = app.swap(Ledger::default());

    let page = app
        .visit("/")
        .keys("B7", "F2")
        .execute("forget()")
        .fill("#editor", "=sum(b2:b5)")
        .assert_value("#editor", "=SUM(B2:B5)")
        .assert_script("document.getElementById('B7').textContent", "1,739")
        .assert_script("logged('keydown', 'input')", ["input insertText \"=sum(b2:b5)\""])
        .execute("forget()")
        .type_in_every("#editor", "/b3", 5.milliseconds())
        .assert_value("#editor", "=SUM(B2:B5)/B3")
        .assert_script("document.getElementById('B7').textContent", "5.61")
        .assert_script(
            "logged('keydown', 'input')",
            [
                "keydown / Slash 0",
                "input insertText \"/\"",
                "keydown b KeyB 0",
                "input insertText \"b\"",
                "keydown 3 Digit3 0",
                "input insertText \"3\"",
            ],
        )
        .append("#editor", "*100")
        .assert_value("#editor", "=SUM(B2:B5)/B3*100")
        .assert_script("document.getElementById('B7').textContent", "560.97")
        .keys("#editor", "Enter")
        .assert_see_in("#save-state", SAVED)
        .await;
    assert_eq!(ledger.saved().sheet.cell("B7"), "=SUM(B2:B5)/B3*100");

    page.keys("B7", "F2")
        .clear("#editor")
        .assert_value("#editor", "")
        .assert_script("document.getElementById('B7').textContent", "")
        .keys("#editor", "Enter")
        .assert_see_in("#save-state", SAVED)
        .await;
    assert_eq!(ledger.saved().sheet.cell("B7"), "");
}

/// The limit puts in its thousands separators at each key, and keeps the caret after the digit it followed.
#[laravel::test]
async fn the_limit_reformats_whether_typed_filled_or_appended(app: Application) {
    let ledger = app.swap(Ledger::default());

    app.visit("/")
        .assert_value("Monthly limit", "1,750")
        .assert_see("Over the limit: Feb, Mar")
        .clear("Monthly limit")
        .assert_see("Every month is within the limit")
        .type_in_every("limit", "12000", 5.milliseconds())
        .assert_value("limit", "12,000")
        .keys("#limit", ["Home", "3", "Delete", "End", "Backspace"])
        .assert_value("#limit", "3,200")
        .fill("Monthly limit", "1760")
        .assert_value("Monthly limit", "1,760")
        .assert_see("Over the limit: Feb, Mar")
        .type_in_slowly("limit", "9")
        .assert_value("limit", "17,609")
        .append("limit", "1")
        .assert_value("limit", "176,091")
        .assert_see("Every month is within the limit")
        .assert_see_in("#save-state", SAVED)
        .await;

    assert_eq!(ledger.saved().sheet.limit, 176_091);
}

/// An emoji of several characters is typed one character at a time, and arrives whole.
#[laravel::test]
async fn accents_and_emoji_typed_slowly_arrive_whole(app: Application) {
    let ledger = app.swap(Ledger::default());

    app.visit("/")
        .keys("A7", "F2")
        .type_in_every("#editor", "Crème brûlée 👩‍💻 ❤️\n", 5.milliseconds())
        .assert_script("document.getElementById('A7').textContent", "Crème brûlée 👩‍💻 ❤️")
        .assert_see_in("#save-state", SAVED)
        .await;

    assert_eq!(ledger.saved().sheet.cell("A7"), "Crème brûlée 👩‍💻 ❤️");
}

#[laravel::test]
async fn the_formula_bar_edits_the_active_cell(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .click("E5")
        .assert_value("Formula", "=SUM(B5:D5)")
        .click("B7")
        .assert_value("formula", "")
        .fill("Formula", "=max(b2:b5)")
        .assert_value("Formula", "=MAX(B2:B5)")
        .assert_script("document.getElementById('B7').textContent", "1,200")
        .assert_missing("#editor")
        .keys("Formula", "Enter")
        .assert_focused("B8")
        .assert_script("ledger.cell('B7')", "=MAX(B2:B5)")
        .keys("B7", "F2")
        .assert_value("#editor", "=MAX(B2:B5)")
        .type_in_slowly("#editor", "+1")
        .assert_value("Formula", "=MAX(B2:B5)+1")
        .await;
}

#[laravel::test]
async fn the_name_box_jumps_to_a_cell_or_selects_a_range(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .fill("Cell", "d4")
        .keys("Cell", "Enter")
        .assert_focused("D4")
        .assert_value("Cell", "D4")
        .fill("cell", "b2:c3")
        .keys("cell", "Enter")
        .assert_see_in("#selection", "B2:C3")
        .assert_see_in("#sum", "Sum: 3,005")
        .fill("#name-box", "K99")
        .keys("#name-box", "Enter")
        .assert_aria_attribute("#name-box", "invalid", "true")
        .assert_focused("#name-box")
        .keys("#name-box", "Escape")
        .assert_focused("B2")
        .assert_value("#name-box", "B2")
        .await;
}

/// A cell is no field, and `fill` refuses it. Typing slowly presses its keys on whatever it's given,
/// so it starts the edit as a person's first key does.
#[laravel::test]
async fn typing_slowly_on_a_cell_presses_keys_on_it(app: Application) {
    let ledger = app.swap(Ledger::default());

    app.visit("/")
        .type_in_every("B7", "42\t", 5.milliseconds())
        .type_in_slowly("@D7", "7\n")
        .assert_script("document.getElementById('B7').textContent", "42")
        .assert_script("document.getElementById('D7').textContent", "7")
        .assert_focused("D8")
        .assert_script("loggedOn('keydown').slice(0, 2)", ["keydown 4 Digit4 0 on B7", "keydown 2 Digit2 0 on editor"])
        .assert_see_in("#save-state", SAVED)
        .await;

    assert_eq!(ledger.saved().sheet.rows[6], ["", "42", "", "7", ""]);
}
