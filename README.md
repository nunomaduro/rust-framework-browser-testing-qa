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

Each application is a real Laravel for Rust app with its own README. Together they hold 1,146 browser tests, written with `app.visit(...)`, and 1 ignored test that reproduces an open [framework bug](#framework-bugs).

| Application | What it stresses | Tests | Ignored |
| --- | --- | --- | --- |
| [`auth-sessions`](apps/auth-sessions) | Registration, login, throttling, CSRF, `acting_as`, logout, admin 403, session data | 134 | 0 |
| [`crud-database`](apps/crud-database) | SQLite models, search, filters, sorting, pagination, `PUT` and `DELETE` forms, `confirm` | 126 | 0 |
| [`forms-validation`](apps/forms-validation) | Every field type and rule, old input, disabled and read-only fields, two forms on a page | 107 | 0 |
| [`inertia-spa`](apps/inertia-spa) | Inertia and React: client-side visits, `useForm` errors, toasts, deferred and partial props | 103 | 0 |
| [`dynamic-ui`](apps/dynamic-ui) | Tabs, modal, accordion, hover and context menus, drag, keyboard, resize, `localStorage` | 115 | 1 |
| [`file-uploads`](apps/file-uploads) | `attach`, file rules that read contents, a faked public disk, CSV import | 102 | 0 |
| [`checkout-wizard`](apps/checkout-wizard) | A four-step checkout in the session: step guards, edits from the review, prices | 118 | 0 |
| [`navigation-history`](apps/navigation-history) | Every URL assertion, redirects, fragments, `pushState`, hash routing, back and forward | 139 | 0 |
| [`cookies-console-isolation`](apps/cookies-console-isolation) | Encrypted and plain cookies, console and JavaScript error assertions, isolation between tests | 101 | 0 |
| [`async-content`](apps/async-content) | Slow pages, fetched data, polling, server-sent events, timers, out-of-order answers | 101 | 0 |

`inertia-spa` needs its frontend built before its tests: `npm ci && npm run build` in its directory.

### Reliability

These runs used the framework at `be445a8`, before the fixes below. Every suite passed every run on an orb: 3 runs each with the default 8 browsers, 2 serial runs each with `--test-threads=1`, and 3 runs of all ten suites at once, which share the 8-browser limit. That is 9,096 test passes and no failures. The ignored repros fail on every run, as expected.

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

### Fixed

The apps found these bugs in the framework at `be445a8`. Commit [`678a2ab`](https://github.com/nunomaduro/rust-framework/commit/678a2ab5e61cabbbea9998d7b25ce9ca72c6e307) on `browser-testing` fixes them, with a regression test for each in the framework. The apps' tests that reproduced them now run in every suite.

| Bug | Tests here |
| --- | --- |
| 1. `fill` left date, time, color, and range inputs unchanged | `forms-validation` `fields::fill_sets_time_color_and_range_inputs`, `signup::a_birthday_in_the_past_is_accepted`, `signup_rejected::a_birthday_in_the_future_is_rejected` |
| 2. `clear` emptied a React-controlled input without React seeing it | `inertia-spa` `forms::clear_empties_a_react_controlled_field`, `tasks::clearing_the_search_shows_every_task` |
| 3. Text inside a closed `<details>` counted as visible | `dynamic-ui` `panels::a_closed_details_hides_its_content` |
| 4. `attach` couldn't choose several files; `attach_files` now does | `file-uploads` `documents::several_files_upload_in_one_submission` |
| 5. `assert_see_link` and `assert_dont_see_link` matched any element's text | `checkout-wizard` `account::an_unreached_step_is_not_a_link`, `review::the_progress_links_reach_every_finished_step` |
| 6. `back` and `forward` did nothing next to an entry on another origin | `navigation-history` `history::back_from_another_origin` |

### Open

This bug has an ignored test that fails until the bug is fixed; run it with `cargo test --test browser -- --ignored`. Its regression test belongs in the framework.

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
