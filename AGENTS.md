# Agent guidance

This repository holds the QA apps for Laravel for Rust's browser testing. Framework bugs these apps find are listed, with repros and fixes, under "Framework bugs" in `README.md`. Their regression tests belong in the framework, not here.

## Future improvements

Writing the browser test suites in `apps/` showed gaps in the framework's browser testing API. Each needed a workaround that every app had to repeat. When the framework adds one of these, remove the workaround from the apps that use it.

### Missing API

3. **Reading the console.** Only `assert_no_console_logs` exists. To check that a page logged a specific message, `cookies-console-isolation` uses `#[should_panic(expected = "...")]` on `assert_no_console_logs`. Add `assert_console_log(text)` or a `console_logs()` getter.
4. **Reading cookies.** `visit(...).cookie(...)` sets a cookie, but nothing reads the browser's cookies. `cookies-console-isolation` reads `document.cookie` from scripts and makes the app print `HttpOnly` cookies on the page. Add a `page.cookie(name)` getter and `assert_cookie(name, value)` on the page, as the HTTP test client has.

### Selector rules that trip tests up

These change how existing selectors resolve, so they need a decision about compatibility first.

6. **Text with `:` or `,` is read as CSS.** `click("Next: Installation")` fails as an invalid selector, and `click("Berries, last first")` fails with only "no element matches". `navigation-history` clicks `#pager a[rel=next]` and checks the label with `assert_see_in` instead. Fall back to text when a selector isn't valid CSS or matches nothing as CSS, or at least explain why in the error, as the bare tag name error does.
7. **`@name` doesn't work inside a compound selector.** `@task-1 button` is invalid, so the apps write `[data-test=task-1] button`. Dusk expands `@name` anywhere in a selector.
8. **Bare tag names aren't CSS.** `body` and `h1` must be written `:is(body)` and `:is(h1)`. The error explains it, but it still caught four apps. Tags joined by spaces, such as `tbody tr`, are read as text too, so the apps prefix an id: `#docs tbody tr`. Treat a known HTML tag name as CSS when no id, name, or text matches.
9. **`press` and `click` can match a link with the same text.** A nav link labeled like a button can win, so the apps keep button labels unique on the page. Make `press` prefer buttons over links.

### Missing API found by the newer apps

13. **Downloads.** The framework removed `page.download` for now, so nothing waits for a download or reads the saved file. `data-table` reads its CSV with `fetch`, through the script that `download_script` in `tests/browser/support.rs` builds, and checks `Content-Disposition` itself. Its `DOWNLOAD_PAGE` script catches the click on the `Blob` link that "Download this page" makes and reads the `Blob`. Add a step that clicks, waits for the download, and returns its file name and contents.
15. **Emulation.** The only setting is `resize`. agent-browser can also set `media` (`prefers-reduced-motion`, `prefers-color-scheme`), a `device` with touch input, a viewport `scale` for the pixel ratio, `offline`, `geo`, and extra `headers`. `responsive-mobile` uses its own reduce-motion setting in place of the media query and tests `srcset` only at a pixel ratio of 1. `offline-pwa` makes its server answer `503` in place of `offline`. `localization` can't send an `Accept-Language` header, and the test browser sends none. Add `emulate_media`, a scale on `resize`, `device`, and request headers on `visit`.
16. **Keys on the focused element.** `keys` always focuses its selector first. `accessibility` presses keys wherever the focus is with `keys(":focus", ...)`, and starts from the top of the page with `keys(":is(body)", "Tab")`. Add a step that presses keys on the focused element.
18. **Accessible names and roles.** Assertions read attributes, not an element's computed accessible name or role, and nothing else shows them. Add `assert_accessible_name` or a selector by role and name, like Playwright's `getByRole`.
20. **The browser's unsaved-changes warning.** The framework accepts a `beforeunload` dialog by itself and leaves the page, so no test can check that the warning opened, or stay on the page. `rich-editor` counts the warnings in `sessionStorage`. Treat it like a `confirm`, which `assert_dialog_opened` and `dismiss_dialog` handle, at least when a test asks for it.
21. **Fields of web components by name.** A component such as `<ui-field name="email">` is the field that the form submits, but its input is in its shadow root, so `fill("email")` fails with "the element isn't an input". A selector can't cross into the shadow root either, so two components with the same label can't be told apart. `design-system` finds its fields by their labels. Let a field step on a component use the input inside it, or let a selector reach into a shadow root.
22. **Holding the mouse.** `drag` presses, moves, and releases without a stop, and only from one element to another. `kanban-canvas` can't hold a card at the edge of the board until it scrolls, or draw a curve, so `HOLD_AT_THE_EDGE` in `tests/browser/board.rs` dispatches pointer events from a script. Add Dusk's `click_and_hold`, `move_mouse`, and `release_mouse`, or `drag_offset`.
