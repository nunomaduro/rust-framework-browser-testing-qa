//! The grid's one tab stop, and where the focus is after Tab, a dialog, and an edit.

use crate::support::*;

#[laravel::test]
async fn the_active_cell_is_the_grids_only_tab_stop(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .assert_count("#grid td[tabindex='0']", 1)
        .assert_attribute("A1", "tabindex", "0")
        .assert_not_focused("A1")
        .click("C3")
        .assert_count("#grid td[tabindex='0']", 1)
        .assert_attribute("C3", "tabindex", "0")
        .assert_attribute("A1", "tabindex", "-1")
        .assert_focused("C3")
        .assert_focused("#grid td")
        .assert_not_focused("A1")
        // Shift and Tab from the field after the grid reach the active cell, and no other.
        .keys("Monthly limit", "Shift+Tab")
        .assert_focused("C3")
        .assert_not_focused("Monthly limit")
        // The keyboard moves the tab stop as the mouse does.
        .keys(":focus", ["ArrowDown", "ArrowRight"])
        .assert_count("#grid td[tabindex='0']", 1)
        .assert_attribute("D4", "tabindex", "0")
        .assert_focused("D4")
        .await;
}

/// Tab moves along the row. At the row's end the grid lets the key go, and the browser moves to the next field.
#[laravel::test]
async fn tab_moves_along_the_row_and_leaves_the_grid_at_its_end(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("C3", ["Tab", "Tab"])
        .assert_focused("E3")
        .keys(":focus", "Shift+Tab")
        .assert_focused("D3")
        .keys(":focus", ["Tab", "Tab"])
        .assert_focused("Monthly limit")
        .assert_not_focused("#grid td")
        // The Tab that arrived isn't typed into the field.
        .assert_value("Monthly limit", "1,750")
        .keys(":focus", "Shift+Tab")
        .assert_focused("E3")
        .keys("A3", "Shift+Tab")
        .assert_focused("Formula")
        // The grid took the four Tabs that stayed in it.
        .assert_script(
            "prevented('keydown')",
            ["keydown Tab Tab 0", "keydown Tab Tab 0", "keydown Tab Tab 0 shift", "keydown Tab Tab 0"],
        )
        .await;
}

/// The same step presses keys wherever the focus is, and from the top of the page.
#[laravel::test]
async fn keys_on_the_focused_element_and_from_the_top_of_the_page(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys(":is(body)", "Tab")
        .assert_focused("Budget")
        .keys(":focus", ["Tab", "Tab"])
        .assert_focused("Add row")
        .keys(":focus", "Enter")
        .assert_count("#grid tbody tr", 9)
        .assert_focused("A9")
        .keys(":focus", ["x", "Tab"])
        .assert_script("document.getElementById('A9').textContent", "x")
        .assert_focused("B9")
        .await;
}

/// A row's heading can't take the focus, so the keys would go to the element that has it.
#[laravel::test]
#[should_panic(expected = "the element matching `@row-5` isn't visible and focused")]
async fn keys_on_an_element_that_cant_take_the_focus_fail(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .click("B2")
        .keys("@row-5", ["ArrowDown", "7"])
        .await;
}

#[laravel::test]
async fn the_focus_returns_to_the_cell_after_a_dialog(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .click("B4")
        .press("Remove rows")
        .assert_dialog_opened("Delete row 4?")
        .dismiss_dialog()
        .assert_focused("B4")
        .assert_not_focused("Remove rows")
        .keys(":focus", "Shift+F2")
        .assert_dialog_opened("Note for B4")
        .accept_prompt("Fuel only")
        .assert_focused("B4")
        .keys(":focus", "Control+-")
        .accept_dialog()
        .assert_focused("B4")
        .assert_script("document.getElementById('B4').textContent", "140")
        // The note left with its row.
        .assert_count("#grid td.noted", 0)
        .await;
}

#[laravel::test]
async fn the_focus_returns_to_the_grid_when_the_editor_closes(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("C3", "F2")
        .assert_focused("#editor")
        .assert_not_focused("C3")
        .keys("#editor", "Escape")
        .assert_focused("C3")
        .assert_not_present("#editor:focus")
        .keys(":focus", ["F2", "Enter"])
        .assert_focused("C4")
        .keys(":focus", ["F2", "Shift+Enter"])
        .assert_focused("C3")
        .keys(":focus", ["F2", "Tab"])
        .assert_focused("D3")
        .keys(":focus", ["F2", "Shift+Tab"])
        .assert_focused("C3")
        // A click outside the grid ends the edit and keeps the focus where the click put it.
        .keys(":focus", ["F2", "1"])
        .click("Monthly limit")
        .assert_missing("#editor")
        .assert_focused("Monthly limit")
        .assert_script("document.getElementById('C3').textContent", "2,951")
        .await;
}
