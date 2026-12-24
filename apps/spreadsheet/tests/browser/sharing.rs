//! Two people on one sheet, and what a reload brings back.

use crate::support::*;

#[laravel::test]
async fn a_second_person_sees_a_change_after_a_reload(app: Application) {
    let ledger = ledger(&app);
    let ada = app.visit("/").await;
    let grace = app.visit("/").await;

    ada.keys("B5", ["2", "0", "0", "Enter"]).assert_see_in("#save-state", SAVED).await;
    grace
        .assert_script(&cell("B5"), "140")
        .refresh()
        .assert_script(&cell("B5"), "200")
        .assert_script(&cell("B6"), "1,799")
        .assert_see("Over the limit: Jan, Feb, Mar")
        // Grace's own change goes on top of Ada's.
        .keys("C5", ["1", "Enter"])
        .assert_see_in("#save-state", SAVED)
        .await;
    ada.refresh().assert_script(&cell("E5"), "331").assert_script(&cell("B5"), "200").await;

    assert_eq!(ledger.saved().saves, 2);
}

#[laravel::test]
async fn a_reload_shows_everything_that_was_saved(app: Application) {
    ledger(&app);

    app.visit("/")
        .keys("A7", ["=", "m", "i", "n", "(", "B", "2", ":", "D", "5", ")", "Enter"])
        .keys("B2", "Shift+F2")
        .accept_prompt("Goes up in April")
        .fill("Monthly limit", "1790")
        .assert_see_in("#save-state", SAVED)
        .refresh()
        .assert_script(&typed("A7"), "=MIN(B2:D5)")
        .assert_script(&cell("A7"), "75")
        .assert_value("Monthly limit", "1,790")
        .assert_see("Over the limit: Mar")
        .hover("B2")
        .assert_see_in("#note", "Goes up in April")
        // What was only on the page is gone: the selection, and the steps to undo.
        .assert_script(SELECTED, ["A1"])
        .assert_button_disabled("Undo")
        .await;
}
