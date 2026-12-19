# Agent guidance

This repository holds the QA apps for Laravel for Rust's browser testing. Framework bugs these apps find are listed, with repros and fixes, under "Framework bugs" in `README.md`. Their regression tests belong in the framework, not here.

## Future improvements

Writing the browser test suites in `apps/` showed gaps in the framework's browser testing API. Each needed a workaround that every app had to repeat. When the framework adds one of these, remove the workaround from the apps that use it.

### Missing API

1. **Table-driven tests.** Every app defines a `cases!` macro in `tests/browser/support.rs` that turns rows into separate `#[laravel::test]` functions. Pest has datasets (`->with([...])`). The framework could support cases on `#[laravel::test]` directly, such as `#[laravel::test(cases(...))]` or an rstest-style `#[case]`.
2. **Dialogs.** `crud-database` and `inertia-spa` replace `window.confirm` through `page.script(...)` to answer and count confirm dialogs (`answer_confirm` in `inertia-spa`). Dusk has `acceptDialog` and `dismissDialog`. Add `accept_dialog()` and `dismiss_dialog()`.
3. **Reading the console.** Only `assert_no_console_logs` exists. To check that a page logged a specific message, `cookies-console-isolation` uses `#[should_panic(expected = "...")]` on `assert_no_console_logs`. Add `assert_console_log(text)` or a `console_logs()` getter.
4. **Reading cookies.** `visit(...).cookie(...)` sets a cookie, but nothing reads the browser's cookies. `cookies-console-isolation` reads `document.cookie` from scripts and makes the app print `HttpOnly` cookies on the page. Add a `page.cookie(name)` getter and `assert_cookie(name, value)` on the page, as the HTTP test client has.
5. **Pausing.** Negative assertions such as `assert_dont_see` pass as soon as they hold, so they can't show that something never happens later. `async-content` waits with `page.script("() => new Promise(r => setTimeout(r, 1000))")`, and `realtime`, `progressive-enhancement`, `inertia-vue`, and `responsive-mobile` define a `pause` helper that sleeps with tokio. Pest has `wait()`. Add a `pause(ms)` step.

### Selector rules that trip tests up

These change how existing selectors resolve, so they need a decision about compatibility first.

6. **Text with `:` or `,` is read as CSS.** `click("Next: Installation")` fails as an invalid selector, and `click("Berries, last first")` fails with only "no element matches". `navigation-history` clicks `#pager a[rel=next]` and checks the label with `assert_see_in` instead. Fall back to text when a selector isn't valid CSS or matches nothing as CSS, or at least explain why in the error, as the bare tag name error does.
7. **`@name` doesn't work inside a compound selector.** `@task-1 button` is invalid, so the apps write `[data-test=task-1] button`. Dusk expands `@name` anywhere in a selector.
8. **Bare tag names aren't CSS.** `body` and `h1` must be written `:is(body)` and `:is(h1)`. The error explains it, but it still caught four apps. Tags joined by spaces, such as `tbody tr`, are read as text too, so the apps prefix an id: `#docs tbody tr`. Treat a known HTML tag name as CSS when no id, name, or text matches.
9. **`press` and `click` can match a link with the same text.** A nav link labeled like a button can win, so the apps keep button labels unique on the page. Make `press` prefer buttons over links.

### Missing API found by the newer apps

13. **Downloads.** Nothing waits for a download or reads the saved file, and clicking one is slow (bug 9 in `README.md`). `data-table` reads its CSV with `fetch` in `download` in `tests/browser/support.rs` and checks `Content-Disposition` itself. Add a step that clicks, waits for the download, and returns its file name and contents.
14. **Tabs and frames.** A click that opens a tab moves the test into it with no way back, and steps can't see inside an iframe. `windows-frames` reaches same-origin frames through `script` and `contentDocument`, closes popups with `close_helper`, and can't act in two tabs at all. agent-browser has `tab` and `frame` commands. Add tab switching and a `within_frame(selector, ...)` scope.
15. **Emulation.** The only setting is `resize`. agent-browser can also set `media` (`prefers-reduced-motion`, `prefers-color-scheme`), a `device` with touch input, a viewport `scale` for the pixel ratio, `offline`, `geo`, and extra `headers`. `responsive-mobile` uses its own reduce-motion setting in place of the media query and tests `srcset` only at a pixel ratio of 1. `localization` can't send an `Accept-Language` header, and the test browser sends none. Add `emulate_media`, a scale on `resize`, `device`, and request headers on `visit`.
16. **Keys on the focused element.** `keys` always focuses its selector first. `accessibility` presses keys wherever the focus is with `keys(":focus", ...)`, through `press_keys`, and starts from the top of the page with `keys(":is(body)", "Tab")`. Add a step that presses keys on the focused element.
17. **Double and modified clicks.** There's no `double_click`, and no click with Shift, Control, or Meta held. `data-table` extends its selection with Shift and the arrow keys rather than a Shift-click. Add `double_click` and a click with modifiers.
18. **Accessible names and roles.** Assertions read attributes, not an element's computed accessible name or role, which appear only in the accessibility snapshot of a failure report. Add `assert_accessible_name` or a selector by role and name, like Playwright's `getByRole`.
19. **Two browsers in one test.** `realtime` starts a second application on the same state for a second person (`pair` in `tests/browser/support.rs`). Each browser takes a browser slot, and a test waits for its second slot without a time limit, so `pair` runs those tests one at a time behind a mutex. Add a way to open a second browser in a test that reserves both slots at once.

### Smaller gaps

10. `Page` isn't `Clone`, so tests that loop reassign one `let mut page`.
11. `assert_script` only checks equality. `navigation-history` reads `window.scrollY` with `page.script` and asserts it's over 100 by hand.
12. `inertia-spa` checks that a visit stayed client-side by setting a marker on `window` (`assert_same_document` in its `support.rs`). A built-in helper may be too specific to Inertia to be worth adding. `inertia-vue` and `progressive-enhancement` use the same marker.
20. `script` that returns a DOM object, such as a frame's `Window`, fails with "Object reference chain is too long". `windows-frames` returns plain values instead. The error could say that the value can't be serialized.
