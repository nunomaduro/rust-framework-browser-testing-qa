# Windows and frames

A reading room whose links open new tabs, a helper popup that sends messages to the page that opened it, and a page of iframes: one from the same origin, one from another origin, one that the other origin refuses to frame, an inline `srcdoc` frame, and a sandboxed frame. The widgets in the frames talk to their parent with `postMessage`.

## What it stresses, and what a test can't reach

A test drives one tab, and steps and assertions read only its top document. This app checks how far that goes:

- **A click that opens a tab or popup moves the test into it.** The test then has no way back to the first tab: `back()` in the new tab does nothing. When a popup closes itself, the test is back in its opener's tab.
- **A test can't act in two tabs.** The opener's own "Close the helper" button, and anything else on the first tab while a popup is open, are out of reach.
- **Frames are invisible to steps and assertions.** `assert_see`, `click`, and `fill` don't find anything inside an iframe. A same-origin or `srcdoc` frame is reached through `script` and the frame's `contentDocument`, which the tests use for notes and resizing. A frame from another origin can't be reached at all, so its widget is checked only through the messages it sends.
- The default `X-Frame-Options: SAMEORIGIN` from `SecurityHeaders` stops another origin from framing a page, so the app moves `SecurityHeaders` into the `web` group and leaves it off `/widget`. `localhost` on the test server's port is the second origin.

Clicking a button that closes its own window can hang for 15 seconds, so most popup tests close the helper on a timer with `close_helper` in `tests/browser/support.rs`, and eight ignored tests reproduce the hang.

## Running

```shell
cargo test --test browser
```

The suite has 109 tests, eight of them ignored.

## Framework bugs

| Test | Bug |
| --- | --- |
| `popup::closing_with_the_button_1` to `_8` | [10. A click that closes its own window can hang for 15 seconds](../../README.md#framework-bugs) |
