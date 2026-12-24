# Windows and frames

A reading room whose links open new tabs, a helper popup that sends messages to the page that opened it, and a page of iframes: one from the same origin, one from another origin, one that the other origin refuses to frame, an inline `srcdoc` frame, and a sandboxed frame. The widgets in the frames talk to their parent with `postMessage`.

## What it stresses, and what a test can't reach

Steps and assertions read one tab's top document. This app checks how the framework's tab steps reach past it, and what a script can do for frames:

- **A click that opens a tab or popup moves the test into it.** `switch_to_tab(0)` goes back to the first tab while the other stays open, and `assert_tab_count` checks how many are open. The opener's "Close the helper" button closes a helper the test has left. When a popup closes itself, the test is back in its opener's tab.
- **No step reaches inside a frame.** The framework removed `within_frame`, so the tests send notes and resize a same-origin or `srcdoc` frame with scripts on its `contentDocument`, and check that steps don't see a frame's content.
- **A frame from another origin, or a sandboxed one, is out of a script's reach too.** The widget from another origin is checked only through the messages it sends.
- The default `X-Frame-Options: SAMEORIGIN` from `SecurityHeaders` stops another origin from framing a page, so the app moves `SecurityHeaders` into the `web` group and leaves it off `/widget`. `widgets.localhost` is the second origin.

## Running

```shell
cargo test --test browser
```

The suite has 123 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `popup::closing_with_the_button_1` to `_8` | [10. A click that closed its own window could hang for 15 seconds](../../README.md#framework-bugs) |
