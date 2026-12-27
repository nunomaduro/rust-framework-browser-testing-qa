//! Two people on one sheet, and what a reload brings back.

use crate::support::*;

#[laravel::test]
async fn a_second_person_sees_a_change_after_a_reload(app: Application) {
    let ledger = app.swap(Ledger::default());
    let ada = app.visit("/").await;
    let grace = app.visit("/").await;

    ada.keys("B5", ["2", "0", "0", "Enter"]).assert_see_in("#save-state", SAVED).await;
    grace
        .assert_script("document.getElementById('B5').textContent", "140")
        .refresh()
        .assert_script("document.getElementById('B5').textContent", "200")
        .assert_script("document.getElementById('B6').textContent", "1,799")
        .assert_see("Over the limit: Jan, Feb, Mar")
        // Grace's own change goes on top of Ada's.
        .keys("C5", ["1", "Enter"])
        .assert_see_in("#save-state", SAVED)
        .await;
    ada.refresh().assert_script("document.getElementById('E5').textContent", "331").assert_script("document.getElementById('B5').textContent", "200").await;

    assert_eq!(ledger.saved().saves, 2);
}

#[laravel::test]
async fn a_reload_shows_everything_that_was_saved(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("A7", ["=", "m", "i", "n", "(", "B", "2", ":", "D", "5", ")", "Enter"])
        .keys("B2", "Shift+F2")
        .accept_prompt("Goes up in April")
        .fill("Monthly limit", "1790")
        .assert_see_in("#save-state", SAVED)
        .refresh()
        .assert_script("ledger.cell('A7')", "=MIN(B2:D5)")
        .assert_script("document.getElementById('A7').textContent", "75")
        .assert_value("Monthly limit", "1,790")
        .assert_see("Over the limit: Mar")
        .hover("B2")
        .assert_see_in("#note", "Goes up in April")
        // What was only on the page is gone: the selection, and the steps to undo.
        .assert_script(SELECTED, ["A1"])
        .assert_button_disabled("Undo")
        .await;
}
