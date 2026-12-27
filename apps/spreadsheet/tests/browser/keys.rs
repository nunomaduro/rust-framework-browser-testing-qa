//! Every kind of key that `keys` takes: characters, names, function keys, modifiers, and chords.

use crate::support::*;

#[laravel::test]
async fn arrows_and_their_short_names_move_the_selection(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("B2", ["ArrowDown", "ArrowRight", "down", "RIGHT", "Up", "left"])
        .assert_focused("C3")
        .assert_not_focused("B2")
        .assert_value("Cell", "C3")
        .assert_script(SELECTED, ["C3"])
        .assert_script(
            "logged('keydown')",
            [
                "keydown ArrowDown ArrowDown 0",
                "keydown ArrowRight ArrowRight 0",
                "keydown ArrowDown ArrowDown 0",
                "keydown ArrowRight ArrowRight 0",
                "keydown ArrowUp ArrowUp 0",
                "keydown ArrowLeft ArrowLeft 0",
            ],
        )
        .await;
}

#[laravel::test]
async fn home_end_and_the_page_keys_jump_across_the_sheet(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("C3", "End")
        .assert_focused("E3")
        .keys(":focus", "Home")
        .assert_focused("A3")
        .keys(":focus", "PageDown")
        .assert_focused("A8")
        .keys(":focus", "PageUp")
        .assert_focused("A3")
        .keys(":focus", "Control+End")
        .assert_focused("E8")
        .keys(":focus", "Control+Home")
        .assert_focused("A1")
        .keys(":focus", ["ArrowRight", "Control+ArrowDown"])
        .assert_focused("B8")
        .await;
}

/// The page with the list of shortcuts handles no key, so its log shows what the browser got and nothing else.
#[laravel::test]
async fn key_names_ignore_case_and_have_short_forms(app: Application) {
    app.visit("/shortcuts")
        .keys(
            ":is(body)",
            [
                "enter", "RETURN", "Esc", "escape", "space", "Backspace", "DELETE", "insert", "pageup", "home", "F2", "f12", "F24",
                "contextmenu", "CapsLock", "numlock", "ScrollLock", "pause", "PrintScreen", "ctrl", "cmd", "command", "tab",
            ],
        )
        .assert_script(
            "logged('keydown')",
            [
                "keydown Enter Enter 0",
                "keydown Enter Enter 0",
                "keydown Escape Escape 0",
                "keydown Escape Escape 0",
                "keydown ␣ Space 0",
                "keydown Backspace Backspace 0",
                "keydown Delete Delete 0",
                "keydown Insert Insert 0",
                "keydown PageUp PageUp 0",
                "keydown Home Home 0",
                "keydown F2 F2 0",
                "keydown F12 F12 0",
                "keydown F24 F24 0",
                "keydown ContextMenu ContextMenu 0",
                "keydown CapsLock CapsLock 0",
                "keydown NumLock NumLock 0",
                "keydown ScrollLock ScrollLock 0",
                "keydown Pause Pause 0",
                "keydown PrintScreen PrintScreen 0",
                "keydown Control ControlLeft 1 ctrl",
                "keydown Meta MetaLeft 1 meta",
                "keydown Meta MetaLeft 1 meta",
                "keydown Tab Tab 0",
            ],
        )
        .assert_script("events.filter((event) => event.type === 'keyup').length", 23)
        .assert_script("logged().some((event) => event.includes('repeat'))", false)
        .assert_path_is("/shortcuts")
        .await;
}

/// A capital or a symbol comes alone, where a keyboard sends Shift first.
#[laravel::test]
async fn a_capital_or_a_symbol_is_pressed_without_shift(app: Application) {
    app.visit("/shortcuts")
        .keys(":is(body)", ["a", "A", "!", "?", "{", "+", "_", "5", "KeyQ", "Digit5"])
        .assert_script(
            "logged('keydown', 'keyup')",
            [
                "keydown a KeyA 0",
                "keyup a KeyA 0",
                "keydown A KeyA 0",
                "keyup A KeyA 0",
                "keydown ! Digit1 0",
                "keyup ! Digit1 0",
                "keydown ? Slash 0",
                "keyup ? Slash 0",
                "keydown { BracketLeft 0",
                "keyup { BracketLeft 0",
                "keydown + Equal 0",
                "keyup + Equal 0",
                "keydown _ Minus 0",
                "keyup _ Minus 0",
                "keydown 5 Digit5 0",
                "keyup 5 Digit5 0",
                "keydown q KeyQ 0",
                "keyup q KeyQ 0",
                "keydown 5 Digit5 0",
                "keyup 5 Digit5 0",
            ],
        )
        .await;
}

#[laravel::test]
async fn shift_in_a_chord_gives_the_key_its_shifted_character(app: Application) {
    app.visit("/shortcuts")
        .keys(":is(body)", ["Shift+a", "Shift+1", "Shift+Digit5", "Shift+KeyQ", "Shift+?", "Shift+="])
        .assert_script(
            "logged('keydown')",
            [
                "keydown Shift ShiftLeft 1 shift",
                "keydown A KeyA 0 shift",
                "keydown Shift ShiftLeft 1 shift",
                "keydown ! Digit1 0 shift",
                "keydown Shift ShiftLeft 1 shift",
                "keydown % Digit5 0 shift",
                "keydown Shift ShiftLeft 1 shift",
                "keydown Q KeyQ 0 shift",
                "keydown Shift ShiftLeft 1 shift",
                "keydown ? Slash 0 shift",
                "keydown Shift ShiftLeft 1 shift",
                "keydown + Equal 0 shift",
            ],
        )
        .await;
}

#[laravel::test]
async fn left_and_right_modifiers_differ_in_code_and_location(app: Application) {
    app.visit("/shortcuts")
        .keys(":is(body)", ["Shift", "ShiftLeft", "ShiftRight", "ControlRight", "Alt", "AltRight", "MetaLeft", "MetaRight"])
        .assert_script(
            "logged('keydown', 'keyup')",
            [
                "keydown Shift ShiftLeft 1 shift",
                "keyup Shift ShiftLeft 1",
                "keydown Shift ShiftLeft 1 shift",
                "keyup Shift ShiftLeft 1",
                "keydown Shift ShiftRight 2 shift",
                "keyup Shift ShiftRight 2",
                "keydown Control ControlRight 2 ctrl",
                "keyup Control ControlRight 2",
                "keydown Alt AltLeft 1 alt",
                "keyup Alt AltLeft 1",
                "keydown Alt AltRight 2 alt",
                "keyup Alt AltRight 2",
                "keydown Meta MetaLeft 1 meta",
                "keyup Meta MetaLeft 1",
                "keydown Meta MetaRight 2 meta",
                "keyup Meta MetaRight 2",
            ],
        )
        .await;
}

#[laravel::test]
async fn a_chord_presses_its_keys_in_order_and_releases_them_in_reverse(app: Application) {
    app.visit("/shortcuts")
        .keys(":is(body)", ["Control+Shift+z", "ControlRight+AltRight+Delete", "Alt+ArrowDown", "Control++", "Meta+Shift"])
        .assert_script(
            "logged('keydown', 'keyup')",
            [
                "keydown Control ControlLeft 1 ctrl",
                "keydown Shift ShiftLeft 1 ctrl+shift",
                "keydown Z KeyZ 0 ctrl+shift",
                "keyup Z KeyZ 0 ctrl+shift",
                "keyup Shift ShiftLeft 1 ctrl",
                "keyup Control ControlLeft 1",
                "keydown Control ControlRight 2 ctrl",
                "keydown Alt AltRight 2 ctrl+alt",
                "keydown Delete Delete 0 ctrl+alt",
                "keyup Delete Delete 0 ctrl+alt",
                "keyup Alt AltRight 2 ctrl",
                "keyup Control ControlRight 2",
                "keydown Alt AltLeft 1 alt",
                "keydown ArrowDown ArrowDown 0 alt",
                "keyup ArrowDown ArrowDown 0 alt",
                "keyup Alt AltLeft 1",
                "keydown Control ControlLeft 1 ctrl",
                "keydown + Equal 0 ctrl",
                "keyup + Equal 0 ctrl",
                "keyup Control ControlLeft 1",
                "keydown Meta MetaLeft 1 meta",
                "keydown Shift ShiftLeft 1 shift+meta",
                "keyup Shift ShiftLeft 1 meta",
                "keyup Meta MetaLeft 1",
            ],
        )
        // No chord typed its character, since a modifier other than Shift was down.
        .assert_script("logged('beforeinput', 'input')", Vec::<String>::new())
        .await;
}

#[laravel::test]
async fn caps_lock_does_not_capitalize_the_keys_after_it(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .clear("Cell")
        .keys("Cell", ["CapsLock", "b", "4", "Enter"])
        .assert_script("logged('keydown')[1]", "keydown b KeyB 0")
        .assert_focused("B4")
        .await;
}

#[laravel::test]
async fn f2_edits_the_cell_with_the_caret_at_its_end(app: Application) {
    let ledger = app.swap(Ledger::default());

    app.visit("/")
        .keys("B3", "F2")
        .assert_focused("#editor")
        .assert_value("#editor", "310")
        .keys("#editor", ["0", "Home", "Delete", "End", "Backspace", "5", "Enter"])
        .assert_missing("#editor")
        .assert_focused("B4")
        .assert_script("document.getElementById('B3').textContent", "105")
        .assert_script("document.getElementById('E3').textContent", "740")
        .assert_script("document.getElementById('B6').textContent", "1,534")
        .assert_see_in("#save-state", SAVED)
        .await;

    assert_eq!(ledger.saved().sheet.cell("B3"), "105");
}

/// The key that starts the edit goes to the cell, and its character to the editor that the cell opens.
#[laravel::test]
async fn typing_on_a_cell_starts_an_edit_with_that_character(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("B7", ["4", "2", "Enter"])
        .assert_script("document.getElementById('B7').textContent", "42")
        .assert_focused("B8")
        .assert_script(
            "loggedOn('keydown', 'input', 'keyup')",
            [
                "keydown 4 Digit4 0 on B7",
                "input insertText \"4\" on editor",
                "keyup 4 Digit4 0 on editor",
                "keydown 2 Digit2 0 on editor",
                "input insertText \"2\" on editor",
                "keyup 2 Digit2 0 on editor",
                "keydown Enter Enter 0 on editor",
                "keyup Enter Enter 0 on B8",
            ],
        )
        .await;
}

#[laravel::test]
async fn symbols_and_letters_write_a_formula(app: Application) {
    let ledger = app.swap(Ledger::default());

    app.visit("/")
        .keys("E7", ["=", "b", "2", "+", "C", "2", "*", "(", "1", "-", "3", ")", "/", "4", "Tab"])
        .assert_script("ledger.cell('E7')", "=B2+C2*(1-3)/4")
        .assert_script("document.getElementById('E7').textContent", "600")
        .assert_focused("E7")
        .assert_see_in("#save-state", SAVED)
        .await;

    assert_eq!(ledger.saved().sheet.cell("E7"), "=B2+C2*(1-3)/4");
}

#[laravel::test]
async fn a_chord_whose_key_is_a_plus_inserts_a_row(app: Application) {
    let ledger = app.swap(Ledger::default());

    app.visit("/")
        .keys("B3", "Control++")
        .assert_count("#grid tbody tr", 9)
        .assert_script("document.getElementById('B3').textContent", "")
        .assert_script("document.getElementById('A4').textContent", "Groceries")
        .assert_script("ledger.cell('B7')", "=SUM(B2:B6)")
        .assert_focused("B3")
        .keys(":focus", "Control+Shift++")
        .assert_count("#grid tbody tr", 10)
        .assert_script("ledger.cell('E8')", "=SUM(E2:E7)")
        .assert_script("document.getElementById('E8').textContent", "5,304")
        .assert_script("prevented('keydown')", ["keydown + Equal 0 ctrl", "keydown + Equal 0 ctrl+shift"])
        .assert_see_in("#save-state", SAVED)
        .await;

    assert_eq!(ledger.saved().sheet.rows.len(), 10);
}

#[laravel::test]
async fn control_minus_deletes_the_row_once_the_dialog_is_accepted(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("C4", "Control+-")
        .assert_dialog_opened("Delete row 4?")
        .dismiss_dialog()
        .assert_count("#grid tbody tr", 8)
        .assert_focused("C4")
        .keys(":focus", "Control+-")
        .accept_dialog()
        .assert_count("#grid tbody tr", 7)
        .assert_script("document.getElementById('A4').textContent", "Utilities")
        .assert_script("ledger.cell('C5')", "=SUM(C2:C4)")
        .assert_script("document.getElementById('C5').textContent", "1,650")
        .assert_focused("C4")
        .await;
}

#[laravel::test]
async fn shift_space_selects_the_row_and_control_space_the_column(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("C3", "Shift+Space")
        .assert_script(SELECTED, ["A3", "B3", "C3", "D3", "E3"])
        .assert_see_in("#selection", "A3:E3")
        .assert_focused("C3")
        .keys(":focus", "Control+Space")
        .assert_see_in("#selection", "C1:C8")
        .assert_see_in("#sum", "Sum: 3,540")
        .assert_script("logged('keydown').filter((event) => event.includes('Space'))", ["keydown ␣ Space 0 shift", "keydown ␣ Space 0 ctrl"])
        .await;
}

#[laravel::test]
async fn alt_arrow_down_lists_the_categories(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("A7", "Alt+ArrowDown")
        .assert_count("#suggestions [role=option]", 10)
        .assert_focused("#editor")
        .keys("#editor", ["ArrowDown", "ArrowDown", "ArrowDown", "ArrowUp", "Enter"])
        .assert_script("document.getElementById('A7').textContent", "Groceries")
        .assert_missing("#suggestions")
        .assert_focused("A8")
        // Only column A has a list.
        .keys("B7", "Alt+ArrowDown")
        .assert_missing("#editor")
        .await;
}

#[laravel::test]
async fn control_or_meta_a_selects_every_cell_and_in_the_editor_every_character(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("C3", "ControlOrMeta+a")
        .assert_see_in("#selection", "A1:E8")
        .assert_count("#grid td[aria-selected=true]", 40)
        .assert_focused("C3")
        .keys(":focus", ["Escape", "F2"])
        .keys("#editor", ["ControlOrMeta+a", "7", "Enter"])
        .assert_script("document.getElementById('C3').textContent", "7")
        .assert_script(SELECTED, ["C4"])
        .await;
}

#[laravel::test]
async fn characters_without_a_key_are_typed_into_the_editor(app: Application) {
    let ledger = app.swap(Ledger::default());

    app.visit("/")
        .keys("A7", "F2")
        .keys("#editor", ["C", "a", "f", "é", " ", "ß", "🎉", "預", "Enter"])
        .assert_script("document.getElementById('A7').textContent", "Café ß🎉預")
        .assert_see_in("#save-state", SAVED)
        .await;

    assert_eq!(ledger.saved().sheet.cell("A7"), "Café ß🎉預");
}

/// A keyboard with an `é` key sends a key event for it, which starts the edit as any other character does.
#[laravel::test]
async fn a_character_without_a_key_starts_an_edit_as_any_other(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .fill("Monthly limit", "1800")
        .click("A7")
        .keys(":focus", ["é", "t", "é", "Enter"])
        .assert_script("document.getElementById('A7').textContent", "été")
        .assert_value("Monthly limit", "1,800")
        .assert_focused("A8")
        .await;
}

#[laravel::test]
async fn a_newline_given_to_keys_is_enter_and_a_tab_is_tab(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("B7", ["5", "\t", "6", "\n"])
        .assert_script("document.getElementById('B7').textContent", "5")
        .assert_script("document.getElementById('C7').textContent", "6")
        .assert_focused("B8")
        .await;
}

#[laravel::test]
async fn the_menu_key_opens_the_context_menu(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("C3", "ContextMenu")
        .assert_visible("#menu")
        .assert_focused("Insert row above")
        .await;
}

#[laravel::test]
async fn shift_f10_opens_the_context_menu(app: Application) {
    app.swap(Ledger::default());

    app.visit("/")
        .keys("C3", "Shift+F10")
        .assert_visible("#menu")
        .assert_focused("Insert row above")
        .await;
}

/// The whole list is checked first, so the keys before the unknown one aren't pressed either.
#[laravel::test]
async fn an_unknown_key_fails_the_step_before_any_key_is_pressed(app: Application) {
    let ledger = app.swap(Ledger::default());
    let page = app.visit("/").click("B2").execute("forget()").await;

    // `control+a` is a chord in any case, but `ControlOrMeta` only as it's written here.
    let unknown = [
        "Numpad1",
        "NumpadEnter",
        "Del",
        "AltGraph",
        "F25",
        "a+b",
        "Shift+",
        "Control+Enter+a",
        "Control+é",
        "controlormeta+a",
        "❤️",
    ];
    for key in unknown {
        let message = failure(page.keys(":focus", ["Delete", key, "Control+s"])).await;

        assert!(message.contains(&format!("failed: `{key}` isn't a key. Use a character, a name such as `Enter`")), "{message}");
    }

    page.assert_script("logged()", Vec::<String>::new()).assert_script("document.getElementById('B2').textContent", "1,200").await;
    assert_eq!(ledger.saved().saves, 0);
}
