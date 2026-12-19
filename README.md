# Laravel for Rust QA

Real applications, end-to-end scenarios, and benchmarks for [Laravel for Rust](https://github.com/nunomaduro/rust-framework). They check that the framework's features work together as users use them, catch regressions before a release, and keep comparisons with other tools reproducible.

A bug this repository finds gets its regression test in the framework itself. This repository holds scenarios and numbers, not a second copy of the framework's tests.

## Layout

| Path | What it holds |
| --- | --- |
| `apps/` | Ten Laravel for Rust applications, each with a browser test suite that stresses a different part of the framework. See [Applications](#applications). |
| `benchmarks/browser/` | The same 60 browser tests in Laravel Dusk, Pest with Playwright, and Laravel for Rust, and the scripts that time them. See its [README](benchmarks/browser/README.md). |

Each Rust application pins the framework to a commit in its `Cargo.toml`. Bump the `rev` there to test a newer commit.

## Applications

Each application is a real Laravel for Rust app with its own README. Together they hold 1,137 browser tests, written with `app.visit(...)`, and 9 ignored tests that reproduce [framework bugs](#framework-bugs).

| Application | What it stresses | Tests | Ignored |
| --- | --- | --- | --- |
| [`auth-sessions`](apps/auth-sessions) | Registration, login, throttling, CSRF, `acting_as`, logout, admin 403, session data | 134 | 0 |
| [`crud-database`](apps/crud-database) | SQLite models, search, filters, sorting, pagination, `PUT` and `DELETE` forms, `confirm` | 126 | 0 |
| [`forms-validation`](apps/forms-validation) | Every field type and rule, old input, disabled and read-only fields, two forms on a page | 104 | 3 |
| [`inertia-spa`](apps/inertia-spa) | Inertia and React: client-side visits, `useForm` errors, toasts, deferred and partial props | 101 | 2 |
| [`dynamic-ui`](apps/dynamic-ui) | Tabs, modal, accordion, hover and context menus, drag, keyboard, resize, `localStorage` | 114 | 2 |
| [`file-uploads`](apps/file-uploads) | `attach`, file rules that read contents, a faked public disk, CSV import | 101 | 0 |
| [`checkout-wizard`](apps/checkout-wizard) | A four-step checkout in the session: step guards, edits from the review, prices | 117 | 1 |
| [`navigation-history`](apps/navigation-history) | Every URL assertion, redirects, fragments, `pushState`, hash routing, back and forward | 138 | 1 |
| [`cookies-console-isolation`](apps/cookies-console-isolation) | Encrypted and plain cookies, console and JavaScript error assertions, isolation between tests | 101 | 0 |
| [`async-content`](apps/async-content) | Slow pages, fetched data, polling, server-sent events, timers, out-of-order answers | 101 | 0 |

`inertia-spa` needs its frontend built before its tests: `npm ci && npm run build` in its directory.

### Reliability

Every suite passed every run on an orb: 3 runs each with the default 8 browsers, 2 serial runs each with `--test-threads=1`, and 3 runs of all ten suites at once, which share the 8-browser limit. That is 9,096 test passes and no failures. The ignored repros fail on every run, as expected.

| Application | Default (3 runs) | Serial (2 runs) |
| --- | --- | --- |
| `auth-sessions` | 6.3–6.6 s | 39 s |
| `crud-database` | 5.3–5.5 s | 29–32 s |
| `forms-validation` | 5.3–6.1 s | 31–33 s |
| `inertia-spa` | 6.2–6.6 s | 35–44 s |
| `dynamic-ui` | 3.8–4.1 s | 22 s |
| `file-uploads` | 3.7–4.4 s | 22–23 s |
| `checkout-wizard` | 8.6–9.0 s | 54 s |
| `navigation-history` | 3.9–4.2 s | 20–27 s |
| `cookies-console-isolation` | 5.6–5.7 s | 26–28 s |
| `async-content` | 20.1–20.4 s | 133 s |

All ten suites at once took 72, 72, and 101 seconds. `async-content` spends most of its time in deliberate server and timer delays.

## Framework bugs

These bugs are in the framework at the pinned commit, `be445a8`. Each has an ignored test that fails until the bug is fixed; run it with `cargo test --test browser -- --ignored`. Their regression tests belong in the framework.

### 1. `fill` leaves date, time, color, and range inputs unchanged

`fill` runs `agent-browser fill`, which reports success on `<input type=date>`, `time`, `month`, `datetime-local`, `color`, and `range` but leaves the value as it was. Pest fills them through Playwright.

```rust
// <input type="time" name="alarm">
app.visit("/").await.fill("alarm", "07:30").assert_value("alarm", "07:30").await; // the value stays ""
```

- Where: `src/testing/browser/mod.rs:1026` (`Action::Fill`) calls `src/testing/browser/driver.rs:166` (`Driver::fill`).
- Fix: for these input types, set the value in `page.js` through the `HTMLInputElement.prototype` value setter, then dispatch `input` and `change`.
- Repros: `forms-validation` `fields::fill_sets_time_color_and_range_inputs`, `signup::a_birthday_in_the_past_is_accepted`, `signup_rejected::a_birthday_in_the_future_is_rejected`.

### 2. `clear` empties a React-controlled input without React seeing it

`clear(field)` and `fill(field, "")` empty the DOM value, but React's value tracker saw the assignment, so `onChange` never runs and the component keeps the old text. A debounced search never refetches.

```rust
// <input value={search} onChange={(e) => setSearch(e.target.value)}>
app.visit("/tasks?search=plants").await.clear("search").assert_see_in("#count", "3 tasks").await; // stays "1 tasks"
```

- Where: `src/testing/browser/mod.rs:712` (`clear` queues `Action::Fill(String::new())`), then `src/testing/browser/driver.rs:166`.
- Fix: set the value through the prototype's native setter and dispatch `input`, as for bug 1, or select all and press Backspace.
- Repros: `inertia-spa` `forms::clear_empties_a_react_controlled_field`, `tasks::clearing_the_search_shows_every_task`.

### 3. Text inside a closed `<details>` counts as visible

`isVisible` checks the bounding box and `visibility`. Content in a closed `<details>` keeps a non-zero box, so `assert_see` passes and `assert_missing` and `assert_dont_see` fail on text a person can't see.

```rust
// <details><summary>More</summary><p id="secret">Hidden</p></details>
app.visit("/").await.assert_missing("#secret").await; // fails
```

- Where: `src/testing/browser/page.js:107` (`isVisible`).
- Fix: also require `element.checkVisibility({ visibilityProperty: true })`.
- Repro: `dynamic-ui` `panels::a_closed_details_hides_its_content`.

### 4. `attach` can't choose several files

`attach(field, path)` takes one path, so a test can't choose several files for `<input multiple>`. `agent-browser upload` accepts several, and Pest's `attach` takes an array.

- Where: `src/testing/browser/mod.rs:756` (`attach`, `Action::Attach(String)`) and `src/testing/browser/driver.rs:207` (`Driver::upload`).
- Fix: accept one or many paths, hold a `Vec` in `Action::Attach`, and pass them all to `upload`.
- Repro: none, since the API can't express it.

### 5. `assert_dont_see_link` matches any element's text, not only links

`seeLink` and `dontSeeLink` use `find`, which falls back to matching the text of any element. Plain text fails `assert_dont_see_link`, and passes `assert_see_link`.

```rust
// <li>Shipping</li>, with no link
app.visit("/").await.assert_dont_see_link("Shipping").await; // fails: "it's on the page"
```

- Where: `src/testing/browser/page.js:235-236`, through `find` at `page.js:89`.
- Fix: when the selector isn't CSS or `@name`, match only `a` and `[role=link]` elements by their text, as Dusk does.
- Repro: `checkout-wizard` `account::an_unreached_step_is_not_a_link`.

### 6. `back` and `forward` do nothing next to an entry on another origin

`traverse` asks the Navigation API whether it can go back. The API only lists the current origin's entries, so on a page of another origin, such as a payment page or a `data:` URL, `canGoBack` is false and `back` does nothing.

```rust
app.visit("/docs/intro").await
    .navigate("data:text/html,<title>Away</title>")
    .back()
    .assert_path_is("/docs/intro") // still on the data: URL
    .await;
```

- Where: `src/testing/browser/page.js:164-170` (`traverse` returns `null`) and `src/testing/browser/mod.rs:1071` (`Page::traverse`).
- Fix: when the Navigation API can't traverse, call `history.go(delta)` anyway and wait for the URL or document to change, or use the driver's own back and forward and then wait until settled.
- Repro: `navigation-history` `history::back_from_another_origin`.

### 7. A click fails when its element is re-rendered after it's found

A click finds its element and marks it, then asks agent-browser to click the mark. Clicks run once, so when the page replaces the element between those two calls, the step fails with `Element not found: [data-laravel-browser="N"]`. The click never fired, so finding the element again is safe.

This flaked in CI on `inertia-spa` `navigation::back_three_times`, in `.click("Tasks").click("New task")`. An Inertia visit is a `fetch` followed by `pushState`, so it isn't a navigation the step waits for. The second click marked the home page's "New task" link, then React rendered the tasks page's nav in its place. The failure report's URL was already `/tasks`.

```rust
// The page replaces the marked element with an identical one, as a re-render does.
page.script("/* MutationObserver that clones the [data-laravel-browser] element */").await;
page.click("More details").assert_attribute("#more", "open", "").await; // Element not found
```

- Where: `src/testing/browser/mod.rs:985-986`, where a step that runs once locates its element and performs the action with no retry.
- Fix: when the action fails because the marked element is gone, locate it again and retry until the deadline, since nothing was clicked. Separately, `settle` could wait for the `fetch` a click starts, which would also stop the click from marking the old page.
- Repro: `dynamic-ui` `panels::a_click_survives_a_re_render_of_its_element`.

## Running

Browser tests need `agent-browser` and Chrome headless shell:

```shell
npm i -g agent-browser@0.38.1 && agent-browser install --with-deps
npx --yes @puppeteer/browsers@3.3.3 install chrome-headless-shell@159.0.8154.112 --path ~/.agent-browser/browsers
```

Then run an application's browser tests from its directory with `cargo test --test browser`. For the benchmark, run `benchmarks/browser/setup.sh` once, then `benchmarks/browser/bench.sh` or `scale.sh`.

## CI

`.github/workflows/ci.yml` runs every application's browser tests, one job per application, on each push and pull request, against the pinned commits. Every Monday it runs them against the latest commit of the framework's `browser-testing` branch, so a regression shows up within a week of reaching it.
