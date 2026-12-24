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

The suite has 70 tests, 1 of them ignored.

## Framework bugs

`openers::leaving_a_field_that_asks_leaves_its_dialog_to_the_next_step` is ignored, and fails at the pinned commit. See [bug 3](../../README.md#open-bugs): `fill` and `select` fail when taking the focus from another field opens a dialog.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `inert::fill_is_refused_behind_a_modal`, `inert::fill_is_refused_in_an_inert_page`, and the same pair for `append`, `type_in_slowly`, `keys`, and `select` | A step on a field that can't take the focus acted somewhere else |
| `modal::choosing_an_option_that_asks_first_opens_its_dialog`, `openers::a_script_that_opens_a_dialog_leaves_it_to_the_next_step` | `select` and `execute` failed when they opened a dialog |
