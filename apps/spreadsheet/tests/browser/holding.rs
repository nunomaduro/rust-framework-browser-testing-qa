//! Keys held with `with_key_down` while the mouse and the keyboard work.

use crate::support::*;

#[laravel::test]
async fn shift_and_a_click_select_a_range(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .click("B2")
        .execute("forget()")
        .with_key_down("Shift", |page| page.click("D4"))
        .assert_see_in("#selection", "B2:D4")
        .assert_count("#grid td[aria-selected=true]", 9)
        .assert_see_in("#sum", "Sum: 4,879")
        // The range starts at the cell with the focus, which the click on its other end doesn't move.
        .assert_focused("B2")
        .assert_not_focused("D4")
        .assert_script(
            "loggedOn('keydown', 'mousedown', 'mouseup', 'click', 'keyup')",
            [
                "keydown Shift ShiftLeft 1 shift on B2",
                "mousedown button=0 buttons=1 detail=1 shift on D4",
                "mouseup button=0 buttons=0 detail=1 shift on D4",
                "click button=0 buttons=0 detail=1 shift on D4",
                "keyup Shift ShiftLeft 1 on B2",
            ],
        )
        // The key came up, so the next click starts over.
        .click("C3")
        .assert_script(SELECTED, ["C3"])
        .assert_focused("C3")
        .await;
}

#[laravel::test]
async fn control_and_a_click_add_a_cell_and_take_it_out_again(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .click("B2")
        .with_key_down("ControlOrMeta", |page| page.click("D2").click("@D4"))
        .assert_script(SELECTED, ["B2", "D2", "D4"])
        .assert_see_in("#selection", "3 cells")
        .assert_see_in("#sum", "Sum: 2,525")
        .assert_focused("D4")
        .assert_missing("#fill-handle")
        .with_key_down("ControlOrMeta", |page| page.click("D2"))
        .assert_script(SELECTED, ["B2", "D4"])
        .assert_aria_attribute("D2", "selected", "false")
        .click("D2")
        .assert_script(SELECTED, ["D2"])
        .await;
}

/// Three ways to click D4 after B2 and D2: Shift alone replaces the selection with a range, Control
/// alone adds one cell, and the two together add the range.
#[laravel::test]
async fn control_and_shift_held_together_add_a_range(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .click("B2")
        .with_key_down("Control", |page| {
            page.click("D2")
                .execute("forget()")
                .with_key_down("Shift", |page| page.click("D4"))
                .assert_script(SELECTED, ["B2", "D2", "D3", "D4"])
                // Shift came up and Control is still down.
                .click("C6")
        })
        .assert_script(SELECTED, ["B2", "C6", "D2", "D3", "D4"])
        .assert_script(
            "logged('keydown', 'mousedown', 'keyup')",
            [
                "keydown Shift ShiftLeft 1 ctrl+shift",
                "mousedown button=0 buttons=1 detail=1 ctrl+shift",
                "keyup Shift ShiftLeft 1 ctrl",
                "mousedown button=0 buttons=1 detail=1 ctrl",
                "keyup Control ControlLeft 1",
            ],
        )
        .click("B3")
        .assert_script(SELECTED, ["B3"])
        .await;
}

#[laravel::test]
async fn arrows_pressed_while_shift_is_held_extend_the_selection(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .click("B2")
        .execute("forget()")
        .with_key_down("Shift", |page| page.keys(":focus", ["ArrowDown", "Down", "ArrowRight"]))
        .assert_see_in("#selection", "B2:C4")
        .assert_see_in("#sum", "Sum: 3,214")
        .assert_focused("B2")
        .assert_script(
            "logged('keydown', 'keyup')",
            [
                "keydown Shift ShiftLeft 1 shift",
                "keydown ArrowDown ArrowDown 0 shift",
                "keyup ArrowDown ArrowDown 0 shift",
                "keydown ArrowDown ArrowDown 0 shift",
                "keyup ArrowDown ArrowDown 0 shift",
                "keydown ArrowRight ArrowRight 0 shift",
                "keyup ArrowRight ArrowRight 0 shift",
                "keyup Shift ShiftLeft 1",
            ],
        )
        .keys(":focus", "ArrowDown")
        .assert_script(SELECTED, ["B3"])
        .await;
}

/// The chord presses Shift a second time and lets it go, yet the keys after it still come with Shift.
#[laravel::test]
async fn a_chord_that_names_the_held_key_releases_it_for_the_page_only(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .click("B2")
        .execute("forget()")
        .with_key_down("Shift", |page| page.keys(":focus", ["Shift+ArrowDown", "ArrowDown"]))
        .assert_see_in("#selection", "B2:B4")
        .assert_script(
            "logged('keydown', 'keyup')",
            [
                "keydown Shift ShiftLeft 1 shift",
                "keydown Shift ShiftLeft 1 shift",
                "keydown ArrowDown ArrowDown 0 shift",
                "keyup ArrowDown ArrowDown 0 shift",
                "keyup Shift ShiftLeft 1",
                "keydown ArrowDown ArrowDown 0 shift",
                "keyup ArrowDown ArrowDown 0 shift",
                "keyup Shift ShiftLeft 1",
            ],
        )
        .await;
}

#[laravel::test]
async fn text_typed_while_shift_is_held_is_capitals_and_symbols(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("A7", "F2")
        .with_key_down("Shift", |page| page.type_in_every("#editor", "rent 1-/", 5.milliseconds()).keys("#editor", "Enter"))
        .assert_script("document.getElementById('A7').textContent", "RENT !_?")
        // Shift and Enter save the cell and move up.
        .assert_focused("A6")
        .keys(":focus", ["x", "Enter"])
        .assert_script("document.getElementById('A6').textContent", "x")
        .await;
}

#[laravel::test]
async fn control_held_through_a_drag_adds_the_dragged_range(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .click("B2")
        .execute("forget()")
        .with_key_down("Control", |page| page.drag("C3", "D4"))
        .assert_script(SELECTED, ["B2", "C3", "C4", "D3", "D4"])
        .assert_see_in("#selection", "5 cells")
        .assert_script("logged('mousedown', 'mouseup')", ["mousedown button=0 buttons=1 detail=1 ctrl", "mouseup button=0 buttons=0 detail=1 ctrl"])
        .assert_script("logged('mousemove').filter((event) => event.includes('buttons=1')).length", 11)
        .assert_script("logged('mousemove').every((event) => event.endsWith(' ctrl'))", true)
        .drag("C3", "D4")
        .assert_script(SELECTED, ["C3", "C4", "D3", "D4"])
        .await;
}

/// A dialog that opens during the hold takes the key, so the page never hears it come up.
#[laravel::test]
async fn alt_held_through_a_double_click_opens_the_note(app: Application) {
    let ledger = app.swap(Ledger::default());

    app.visit("/")
        .with_key_down("Alt", |page| page.double_click("D3"))
        .assert_dialog_opened("Note for D3")
        .accept_prompt("Includes the party")
        .assert_missing("#editor")
        .assert_script(
            "logged('keydown', 'mousedown', 'click', 'dblclick', 'keyup')",
            [
                "keydown Alt AltLeft 1 alt",
                "mousedown button=0 buttons=1 detail=1 alt",
                "click button=0 buttons=0 detail=1 alt",
                "mousedown button=0 buttons=1 detail=2 alt",
                "click button=0 buttons=0 detail=2 alt",
                "dblclick button=0 buttons=0 detail=2 alt",
            ],
        )
        // The mouse is on the cell already, and a note shows when the mouse comes to its cell.
        .hover("B2")
        .assert_missing("#note")
        .hover("D3")
        .assert_see_in("#note", "Includes the party")
        // Without Alt, a double click edits the cell.
        .double_click("D3")
        .assert_focused("#editor")
        .keys("#editor", "Escape")
        .assert_see_in("#save-state", SAVED)
        .await;

    assert_eq!(ledger.saved().sheet.notes["D3"], "Includes the party");
}

#[laravel::test]
async fn shift_stays_down_across_a_confirm_dialog(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .click("@row-2")
        .assert_see_in("#selection", "A2:E2")
        .with_key_down("Shift", |page| {
            page.click("@row-4")
                .assert_see_in("#selection", "A2:E4")
                .press("Remove rows")
                .assert_dialog_opened("Delete rows 2 to 4?")
                .dismiss_dialog()
                .assert_count("#grid tbody tr", 8)
                .press("Remove rows")
                .accept_dialog()
                .assert_count("#grid tbody tr", 5)
                .assert_script(SELECTED, ["A2"])
                // Still a Shift and a click, after two dialogs.
                .click("C3")
        })
        .assert_see_in("#selection", "A2:C3")
        .assert_script("document.getElementById('A2').textContent", "Utilities")
        .assert_script("document.getElementById('B3').textContent", "140")
        .click("C3")
        .assert_script(SELECTED, ["C3"])
        .await;
}

/// The hold ends on the page that the button opened, which hears the key come up and never heard it go down.
#[laravel::test]
async fn a_held_key_comes_up_on_the_page_that_the_steps_opened(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .with_key_down("Shift", |page| page.press("Keyboard help").assert_path_is("/shortcuts"))
        .assert_script("logged()", ["keyup Shift ShiftLeft 1"])
        // A link opens in a new window when Shift is down, so this click shows that it's up.
        .click("Back to the budget")
        .assert_path_is("/")
        .assert_tab_count(1)
        .await;
}

#[laravel::test]
async fn control_and_a_click_on_a_link_open_a_tab_and_the_first_tab_goes_on(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .with_key_down("Control", |page| page.click("Shortcuts"))
        .assert_tab_count(2)
        .assert_path_is("/shortcuts")
        .switch_to_tab(0)
        .assert_path_is("/")
        .click("C3")
        .with_key_down("Shift", |page| page.click("C5"))
        .assert_script(SELECTED, ["C3", "C4", "C5"])
        .await;
}

/// The failure names the step that failed, not the hold around it. The steps end there, so the key
/// never comes up: a test that catches the failure goes on with Shift down for the rest of the visit.
#[laravel::test]
async fn a_key_stays_down_after_a_step_inside_its_hold_fails(app: Application) {
    app.swap(Ledger::default());
    let page = app.visit("/").click("B2").await;

    let message = failure(page.with_key_down("Shift", |page| page.click("C3").click("#nowhere"))).await;

    assert_eq!(message, "the browser step `click(\"#nowhere\")` failed: no element matches `#nowhere`");
    page.assert_see_in("#selection", "B2:C3")
        .execute("forget()")
        .click("D5")
        .assert_see_in("#selection", "B2:D5")
        .assert_script("logged('mousedown', 'keyup')", ["mousedown button=0 buttons=1 detail=1 shift"])
        .await;

    // Another visit has a keyboard of its own.
    app.visit("/").click("B2").click("D5").assert_script(SELECTED, ["D5"]).await;
}
