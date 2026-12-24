# Native dialogs

Drive, a file manager that asks with the browser's own UI in place of a component library: `confirm` before it deletes, `prompt` to rename and to name a folder, `alert` after an error, a modal `<dialog>` for details and sharing, popovers for row menus and hints, `inert` on the page behind the settings drawer, and a `beforeunload` warning for unsaved notes. The files live in memory on the server, where each test reads what an answer did.

## What it stresses

- every answer to a `confirm` and a `prompt`: OK, Cancel, a prompt's default text, and typed text that is empty, long, quoted, in other scripts, or on two lines
- every way a dialog opens: several from one handler, a timer, a key, a chord, a double click, a right click, a form's `onsubmit`, a link's `onclick`, a page as it loads, a frame inside a modal dialog, a tab that a click opened, and a tab in the background
- steps and reads that run into an open dialog, and a key held for the click that opens one
- an `alert`, which closes by itself, and the `beforeunload` warning on a link, `navigate`, `back`, `refresh`, and a closing tab
- a modal `<dialog>`: Escape, `form method="dialog"` and its `returnValue`, focus, the backdrop, a dialog that scrolls, one inside another, one inside a shadow root, and a non-modal one
- fields behind a modal dialog, in an `inert` page, and under an overlay, for every step that types or chooses
- popovers: `auto`, `manual`, and `hint`, a menu inside a menu, and a menu that lies over other buttons
- `<details name>` groups, `hidden="until-found"`, and a toast in a live region that leaves by itself

## Running

```shell
cargo test --test browser
```

The suite has 69 tests, 12 of them ignored.

## Framework bugs

The ignored tests reproduce two bugs at the pinned commit. Run them with `cargo test --test browser -- --ignored`.

| Test | Bug |
| --- | --- |
| `inert::fill_is_refused_behind_a_modal`, `inert::fill_is_refused_in_an_inert_page`, and the same pair for `append`, `type_in_slowly`, `keys`, and `select` | A step on a field that can't take the focus acts somewhere else |
| `modal::choosing_an_option_that_asks_first_opens_its_dialog`, `openers::a_script_that_opens_a_dialog_leaves_it_to_the_next_step` | `select` and `execute` fail when they open a dialog |

### A step on a field that can't take the focus acts somewhere else

```html
<input id="live" autofocus>
<div inert><input id="dead" value="old"></div>
```

`fill("#dead", "ghost")` passes, empties `#dead`, and leaves "ghost" in `#live`. `append`, `type_in_slowly`, and `keys` type into `#live` too, and `select` changes an inert `<select>`. The same happens to a field behind a modal `<dialog>`, where the text goes to the field inside the dialog, and to a page whose script moves the focus back into a drawer. Each step should fail, since a user can't type there.

The cause is in `src/testing/browser/page.js`: `setValue` (line 428), `select` (456), `focus` (465), and `caretToEnd` (478) call `focus()` and never check that the element took it. `fill_field` (`page.rs:435`), `Action::Keys` (`page.rs:424`), and `Action::TypeSlowly` (`page.rs:398`) then send the text to whatever has the focus.

A fix: after `focus()`, fail unless the element is its root's `activeElement`, for example with "the element can't take the focus: it's inert, or behind a modal dialog". `keys` on an element that was never focusable, such as `:is(body)`, needs to stay allowed. `getComputedStyle(element).interactivity` is `inert` for the `inert` attribute but not behind a modal dialog, so it can't replace the check.

### `select` and `execute` fail when they open a dialog

```html
<select id="access" onchange="confirm('Turn it on?')"><option>Off</option><option>On</option></select>
```

`select("#access", "On").assert_dialog_opened("Turn it on?")` fails at `select` with "a JavaScript confirm dialog is blocking the page", though the step itself opened the dialog. So do `execute("document.querySelector('button').click()")` for a button that asks, `fill` and `clear` on a date input with such an `onchange`, and a `fill` that takes the focus from a field whose `onchange` asks. A click or a key press that opens the same dialog passes.

The cause is `Driver::call` (`src/testing/browser/driver.rs:101`), which ends every command with the "blocking" failure once a dialog opens. `Driver::input` (`driver.rs:120`) treats a dialog as the end of its events, but `select` (`driver.rs:436`), `execute` (`driver.rs:505`), and `setValue` go through `Runtime.evaluate`. A fix: let those three end successfully when a dialog opens after the command was sent, as `input` does.

Until then, `modal::a_key_chooses_an_option_that_asks_first` chooses the option with `keys("#share-access", "a")`.
