//! The mouse on the grid: clicks, double clicks, the context menu, drags, and hovering.

use crate::support::*;

/// A sheet small enough to check a fill by hand.
fn furniture() -> Sheet {
    Sheet::new(&[
        ["Item", "Q1", "Q2", "Q3", "Total"],
        ["Desk", "100", "200", "300", "=SUM(B2:D2)"],
        ["Chair", "10", "20", "30", ""],
        ["Lamp", "1", "2", "3", ""],
        ["", "", "", "", ""],
        ["", "", "", "", ""],
    ])
}

#[laravel::test]
async fn a_click_selects_the_cell_however_it_is_named(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .assert_script(SELECTED, ["A1"])
        .click("C3")
        .assert_focused("C3")
        .assert_value("Cell", "C3")
        .assert_value("Formula", "295")
        .assert_script(
            "loggedOn('mousedown', 'mouseup', 'click', 'dblclick')",
            [
                "mousedown button=0 buttons=1 detail=1 on C3",
                "mouseup button=0 buttons=0 detail=1 on C3",
                "click button=0 buttons=0 detail=1 on C3",
            ],
        )
        .click("@D4")
        .assert_script(SELECTED, ["D4"])
        .click("#grid [data-cell=E5]")
        .assert_script(SELECTED, ["E5"])
        .assert_value("Formula", "=SUM(B5:D5)")
        .assert_see_in("#sum", "Sum: 425")
        // The only cell that says so.
        .click("Groceries")
        .assert_script(SELECTED, ["A3"])
        .assert_count("#grid td[aria-selected=true]", 1)
        .await;
}

#[laravel::test]
async fn a_double_click_edits_the_cell_and_two_clicks_do_not(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .click("C3")
        .click("C3")
        .assert_missing("#editor")
        .assert_script("logged('click', 'dblclick')", ["click button=0 buttons=0 detail=1", "click button=0 buttons=0 detail=1"])
        .execute("forget()")
        .double_click("C3")
        .assert_visible("#editor")
        .assert_focused("#editor")
        .assert_value("#editor", "295")
        .assert_script(
            "loggedOn('mousedown', 'mouseup', 'click', 'dblclick')",
            [
                "mousedown button=0 buttons=1 detail=1 on C3",
                "mouseup button=0 buttons=0 detail=1 on C3",
                "click button=0 buttons=0 detail=1 on C3",
                "mousedown button=0 buttons=1 detail=2 on C3",
                "mouseup button=0 buttons=0 detail=2 on C3",
                "click button=0 buttons=0 detail=2 on C3",
                "dblclick button=0 buttons=0 detail=2 on C3",
            ],
        )
        // A click on another cell saves what the editor holds.
        .type_in_slowly("#editor", "0")
        .click("D5")
        .assert_missing("#editor")
        .assert_script("document.getElementById('C3').textContent", "2,950")
        .assert_focused("D5")
        .await;
}

#[laravel::test]
async fn a_right_click_opens_the_menu_at_the_cell_without_a_click(app: Application) {
    app.swap(Ledger::default());

    let page = app
        .visit("/")
        .click("B2")
        .execute("forget()")
        .right_click("D4")
        .assert_visible("#menu")
        .assert_script(SELECTED, ["D4"])
        .assert_focused("Insert row above")
        .assert_script(
            "logged('mousedown', 'mouseup', 'click', 'contextmenu', 'auxclick')",
            [
                "mousedown button=2 buttons=2 detail=1",
                "contextmenu button=2 buttons=2 detail=0",
                "mouseup button=2 buttons=0 detail=1",
                "auxclick button=2 buttons=0 detail=1",
            ],
        )
        .await;

    // The menu's corner is where the mouse was, in the middle of the cell.
    let (menu, middle): ((f64, f64), (f64, f64)) = page
        .script(
            "const menu = document.querySelector('#menu').getBoundingClientRect();
            const cell = D4.getBoundingClientRect();
            [[menu.left, menu.top], [cell.left + cell.width / 2, cell.top + cell.height / 2]]",
        )
        .await;
    assert!(
        (menu.0 - middle.0).abs() <= 1.0 && (menu.1 - middle.1).abs() <= 1.0,
        "the menu is at {menu:?} and the cell's middle at {middle:?}"
    );

    page.press("Insert row above")
        .assert_missing("#menu")
        .assert_count("#grid tbody tr", 9)
        .assert_script("document.getElementById('D5').textContent", "75")
        .assert_script("document.getElementById('D4').textContent", "")
        .assert_focused("D4")
        .await;
}

/// The arrows and Enter work in the menu, and Escape closes it and returns to the cell.
#[laravel::test]
async fn the_menu_that_a_right_click_opened_works_from_the_keyboard(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .drag("B3", "D4")
        // A right click inside the selection keeps it.
        .right_click("C4")
        .assert_see_in("#selection", "B3:D4")
        .keys(":focus", ["ArrowUp", "ArrowDown", "ArrowDown", "ArrowDown"])
        .assert_focused("Delete row")
        .keys(":focus", "Escape")
        .assert_missing("#menu")
        .assert_focused("B3")
        .right_click("C4")
        .keys(":focus", ["ArrowDown", "ArrowDown", "Enter"])
        .assert_dialog_opened("Delete rows 3 to 4?")
        .accept_dialog()
        .assert_count("#grid tbody tr", 6)
        .assert_script("document.getElementById('B4').textContent", "1,340")
        .assert_missing("#menu")
        .assert_focused("B3")
        .await;
}

#[laravel::test]
async fn a_drag_from_one_cell_to_another_selects_the_range(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .execute("forget()")
        .drag("B2", "D4")
        .assert_see_in("#selection", "B2:D4")
        .assert_see_in("#count", "Count: 9")
        .assert_focused("B2")
        // The button goes down on one cell and up on another, so the click belongs to neither.
        .assert_script(
            "loggedOn('mousedown', 'mouseup', 'click')",
            [
                "mousedown button=0 buttons=1 detail=1 on B2",
                "mouseup button=0 buttons=0 detail=1 on D4",
                "click button=0 buttons=0 detail=1 on grid",
            ],
        )
        .assert_script("logged('mousemove').filter((event) => event.includes('buttons=1')).length", 11)
        // Dragging the other way selects the same cells from the other corner.
        .drag("@D4", "#B3")
        .assert_see_in("#selection", "B3:D4")
        .assert_focused("D4")
        .await;
}

#[laravel::test]
async fn dragging_the_fill_handle_copies_a_formula_down_its_rows(app: Application) {
    let ledger = app.swap(Ledger::new(furniture()));

    app.visit("/")
        .click("E2")
        .assert_visible("@fill-handle")
        .drag("@fill-handle", "E4")
        .assert_see_in("#selection", "E2:E4")
        .assert_script("ledger.cell('E3')", "=SUM(B3:D3)")
        .assert_script("document.getElementById('E3').textContent", "60")
        .assert_script("document.getElementById('E4').textContent", "6")
        // A range fills as a pattern, and a text is copied as it is.
        .drag("A3", "B4")
        .drag("#fill-handle", "A6")
        .assert_script("document.getElementById('A5').textContent", "Chair")
        .assert_script("document.getElementById('B6').textContent", "1")
        .assert_see_in("#save-state", SAVED)
        .await;

    let sheet = ledger.saved().sheet.clone();
    assert_eq!(sheet.rows[3], ["Lamp", "1", "2", "3", "=SUM(B4:D4)"]);
    assert_eq!(sheet.rows[4], ["Chair", "10", "", "", ""]);
    assert_eq!(sheet.rows[5], ["Lamp", "1", "", "", ""]);
}

#[laravel::test]
async fn dragging_a_column_border_resizes_the_column(app: Application) {
    let ledger = app.swap(Ledger::default());
    let page = app.visit("/").assert_script("B2.offsetWidth", 96).await;

    // The border moves as far as the mouse does, from the handle's middle to the middle of column D's
    // heading. The browser reports the mouse in whole pixels.
    let width: u32 = page
        .script(
            "const middle = (id) => { const box = document.getElementById(id).getBoundingClientRect(); return Math.floor(box.left + box.width / 2); };
            96 + middle('column-D') - middle('resize-B')",
        )
        .await;
    assert!(width > 200, "the border should move by more than a column, to {width}");

    page.drag("@resize-B", "#column-D")
        .assert_script("B2.offsetWidth", width)
        .assert_script("C2.offsetWidth", 96)
        .assert_see_in("#save-state", SAVED)
        .refresh()
        .assert_script("B2.offsetWidth", width)
        // Dragging the border back left makes the column narrower, down to its least width.
        .drag("@resize-B", "#column-A")
        .assert_script("B2.offsetWidth", 40)
        .assert_see_in("#save-state", SAVED)
        .await;

    assert_eq!(ledger.saved().sheet.widths, [120, 40, 96, 96, 96]);
}

#[laravel::test]
async fn hovering_a_cell_shows_its_note(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .assert_missing("#note")
        .assert_dont_see("Bus pass renewed in February")
        .hover("C4")
        .assert_see_in("#note", "Bus pass renewed in February")
        .hover("C5")
        .assert_missing("#note")
        // A click leaves the mouse on the cell, so its note shows too.
        .click("C4")
        .assert_visible("#note")
        .hover("Monthly limit")
        .assert_missing("#note")
        .await;
}

/// The click lands on the suggestion before the editor could lose the focus and save the two letters.
#[laravel::test]
async fn a_click_on_a_suggestion_takes_it(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("A7", ["S", "u"])
        .assert_count("#suggestions [role=option]", 1)
        .click("#suggestions [role=option]")
        .assert_script("document.getElementById('A7').textContent", "Subscriptions")
        .assert_missing("#suggestions")
        .assert_focused("A8")
        .await;
}
