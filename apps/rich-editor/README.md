# Rich editor

An article in a rich text editor: a toolbar and shortcuts for bold and italics, a list of people that opens at `@`, paste with and without formatting, copy buttons, and warnings before unsaved changes are lost.

## What it stresses

- `fill`, `append`, `clear`, `type_in_slowly`, and `assert_value` on `contenteditable`, next to keys that format, undo, and save
- a style that a button turns on for the text typed next
- mentions, which are elements inside the text that nobody can edit
- the clipboard, from copy buttons, `ControlOrMeta+c`, `x`, and `v`, and markup that a page writes to it
- a `confirm` on links, and `beforeunload` on reloads, `navigate`, and `back`
- an editor in `designMode` that is the whole body of a frame without a URL of its own, with `click_at` and `keys` on the frame itself. A `contenteditable` body gets no keys that way, because `keys` moves the focus from the body to the frame

The framework accepts the browser's own warning about unsaved changes by itself and leaves the page. The app counts those warnings in `sessionStorage`, because a test can't see them. See item 20 in [`AGENTS.md`](../../AGENTS.md#missing-api-found-by-the-newer-apps).

## Running

```shell
cargo test --test browser
```

The suite has 18 tests.

## Framework regressions

`editing::shortcuts_format_save_and_undo` reproduced [17. Typing at the end of rich text turned off a style that was just turned on](../../README.md#framework-bugs), which is now fixed.
