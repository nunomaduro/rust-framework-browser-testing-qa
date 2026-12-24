# Spreadsheet

Ledger, a budgeting grid: cells with numbers and formulas such as `=SUM(B2:B5)`, ranges, a context menu that inserts and deletes rows, copy and paste, undo and redo, notes, a list of categories, and autosave to the server. Everything works from the keyboard, as it does in a desktop spreadsheet. An "Event log" panel records what each key and mouse event carried, so the tests check exact sequences and not only the result.

## What it stresses

- `keys` with every kind of key: characters, capitals and symbols without Shift, names in any case and their short forms, function keys, left and right modifiers, `ControlOrMeta`, chords (one whose key is `+`), characters that have no key, and eleven names that aren't keys
- the `key`, `code`, `location`, and modifier flags of each `keydown` and `keyup`, and the `button`, `buttons`, and `detail` of each mouse event
- `with_key_down`: Shift and Control with clicks, nested holds, arrows and typed text during a hold, a hold through `drag`, `double_click`, two `confirm` dialogs, and a navigation, and the key after the hold ends or a step inside it fails
- `type_in_slowly` and `type_in_every` into an editor where each key recalculates totals and asks the server for suggestions, with `"\n"` and `"\t"` that save a cell and move on, next to `fill`, `append`, and `clear` on fields that reformat as they're typed in
- `click`, `double_click`, `right_click`, `drag` (a range, the fill handle, a column border), and `hover` on a grid
- the clipboard: a cell, a range as tab-separated lines, text of several lines, a text field's own copy and paste, and a copy in one visit pasted in another
- undo and redo, `Escape`, `Control+s`, and the browser's own shortcuts, which reach the page and do nothing
- a roving `tabindex` with `assert_focused` and `assert_not_focused`: after `Tab` and `Shift+Tab`, a dialog, and the editor closing, and keys on `:focus`, on `:is(body)`, and on an element that can't take the focus
- two people on one sheet

## Running

```shell
cargo test --test browser
```

The suite has 73 tests, 4 of them ignored.

## Framework bugs

These tests fail at the pinned commit. Run them with `cargo test --test browser -- --ignored`.

| Test | Bug |
| --- | --- |
| `keys::a_character_without_a_key_starts_an_edit_as_any_other` | `keys` sends a character that has no US key, such as `é`, with `Input.insertText` and no key event. A page that listens for `keydown` never hears it. When the focused element isn't editable, the text goes into the field that last had a caret, and that field takes the focus back. |
| `keys::a_newline_given_to_keys_is_enter_and_a_tab_is_tab` | `keys(field, "\n")` and `keys(field, "\t")` insert the character as text, with no `Enter` or `Tab` key event, where `type_in_slowly` presses the key. An `<input>` ends up holding a tab character. |
| `keys::the_menu_key_opens_the_context_menu`, `keys::shift_f10_opens_the_context_menu` | The `ContextMenu` key and `Shift+F10` never fire `contextmenu`, because a key without text is sent as `keyDown` and Chrome opens the menu only for `rawKeyDown`. |

## Behaviour the tests pin

These aren't bugs, but they differ from a keyboard on a desk.

| Test | What happens |
| --- | --- |
| `keys::a_capital_or_a_symbol_is_pressed_without_shift` | `keys(selector, "A")` sends the key `A` with no Shift key and no shift flag. |
| `keys::an_unknown_key_fails_the_step_before_any_key_is_pressed` | `ControlOrMeta` is the one name whose case matters: `controlormeta+a` isn't a key. `Numpad1`, `NumpadEnter`, `Del`, and `AltGraph` aren't keys either. |
| `holding::a_chord_that_names_the_held_key_releases_it_for_the_page_only` | Inside `with_key_down("Shift", ...)`, the chord `Shift+ArrowDown` sends a second `keydown` and a `keyup` for Shift. The keys after it still carry the shift flag. |
| `holding::a_held_key_comes_up_on_the_page_that_the_steps_opened` | When the steps inside a hold open another page, that page gets the `keyup` and never got the `keydown`. |
| `holding::alt_held_through_a_double_click_opens_the_note` | A dialog that opens during a hold takes the `keyup`, so the page never hears it. |
| `holding::a_key_stays_down_after_a_step_inside_its_hold_fails` | A test that catches the failure of a step inside a hold goes on with the key down for the rest of the visit. |
| `typing::typing_slowly_on_a_cell_presses_keys_on_it` | `type_in_slowly` presses its keys on an element that isn't a field, which `fill` refuses. |
| `history::the_browsers_own_shortcuts_reach_the_page_and_do_nothing` | `F5`, `Control+r`, `Control+w`, `Control+t`, and `Alt+ArrowLeft` reach the page as key events, and the browser does nothing with them. |
