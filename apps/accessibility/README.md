# Accessibility

Widgets built for keyboards and screen readers: a skip link, a modal dialog that traps the focus, a native `<dialog>`, a toolbar and a listbox with one tab stop each, a menu button, a combobox, live regions, and a booking form whose errors are summarized and linked to their fields.

## What it stresses

- Tab and Shift+Tab order, checked with `keys` and `assert_focused`, including focus that wraps inside a dialog and returns to its opener
- roving `tabindex`, `aria-activedescendant`, type-ahead, and disabled options that the keyboard skips
- ARIA states the scripts keep: `aria-expanded`, `aria-pressed`, `aria-selected`, `aria-current`, `aria-busy`, `aria-invalid`, and `aria-describedby`
- live regions that wait empty, polite and assertive messages from `fetch`, and a counted log of their changes
- a form filled in with the keyboard alone, and an error summary that takes the focus

To press keys wherever the focus already is, the tests use `keys(":focus", ...)`, through `press_keys` in `tests/browser/support.rs`.

## Running

```shell
cargo test --test browser
```

The suite has 129 tests.
