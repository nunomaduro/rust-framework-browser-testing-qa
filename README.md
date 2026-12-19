# Laravel for Rust QA

Real applications, end-to-end scenarios, and benchmarks for [Laravel for Rust](https://github.com/nunomaduro/rust-framework). They check that the framework's features work together as users use them, catch regressions before a release, and keep comparisons with other tools reproducible.

A bug this repository finds gets its regression test in the framework itself. This repository holds scenarios and numbers, not a second copy of the framework's tests.

## Layout

| Path | What it holds |
| --- | --- |
| `apps/` | Twenty Laravel for Rust applications, each with a browser test suite that stresses a different part of the framework. See [Applications](#applications). |
| `benchmarks/browser/` | The same 60 browser tests in Laravel Dusk, Pest with Playwright, and Laravel for Rust, and the scripts that time them. See its [README](benchmarks/browser/README.md). |

Each Rust application pins the framework to a commit in its `Cargo.toml`. Bump the `rev` there to test a newer commit.

## Applications

Each application is a real Laravel for Rust app with its own README. Together they hold 2,340 browser tests, written with `app.visit(...)`. Ten of them are ignored: they reproduce [open framework bugs](#open-bugs) and fail until the framework fixes them. Others reproduce bugs that are now fixed.

| Application | What it stresses | Tests | Ignored |
| --- | --- | --- | --- |
| [`auth-sessions`](apps/auth-sessions) | Registration, login, throttling, CSRF, `acting_as`, logout, admin 403, session data | 134 | 0 |
| [`crud-database`](apps/crud-database) | SQLite models, search, filters, sorting, pagination, `PUT` and `DELETE` forms, `confirm` | 126 | 0 |
| [`forms-validation`](apps/forms-validation) | Every field type and rule, old input, disabled and read-only fields, two forms on a page | 107 | 0 |
| [`inertia-spa`](apps/inertia-spa) | Inertia and React: client-side visits, `useForm` errors, toasts, deferred and partial props | 103 | 0 |
| [`dynamic-ui`](apps/dynamic-ui) | Tabs, modal, accordion, hover and context menus, drag, keyboard, resize, `localStorage` | 116 | 0 |
| [`file-uploads`](apps/file-uploads) | `attach`, file rules that read contents, a faked public disk, CSV import | 102 | 0 |
| [`checkout-wizard`](apps/checkout-wizard) | A four-step checkout in the session: step guards, edits from the review, prices | 118 | 0 |
| [`navigation-history`](apps/navigation-history) | Every URL assertion, redirects, fragments, `pushState`, hash routing, back and forward | 139 | 0 |
| [`cookies-console-isolation`](apps/cookies-console-isolation) | Encrypted and plain cookies, console and JavaScript error assertions, isolation between tests | 101 | 0 |
| [`async-content`](apps/async-content) | Slow pages, fetched data, polling, server-sent events, timers, out-of-order answers | 101 | 0 |
| [`authorization`](apps/authorization) | Gates, policies with `before` and guests, 403 and 404 pages, buttons per user, a second `acting_as` | 159 | 0 |
| [`account-recovery`](apps/account-recovery) | Email verification, password reset, a one-time sign-in link, signed and expired URLs, throttled resends, `travel` | 109 | 0 |
| [`data-table`](apps/data-table) | Sorting, filters, an indeterminate select-all, inline edits, column toggles, CSV downloads | 107 | 2 |
| [`accessibility`](apps/accessibility) | Skip link, focus traps, roving `tabindex`, menu button, combobox, live regions, keyboard-only forms | 129 | 0 |
| [`windows-frames`](apps/windows-frames) | `target=_blank`, popups and `postMessage`, same-origin, cross-origin, and sandboxed frames | 109 | 8 |
| [`realtime`](apps/realtime) | Server-sent events pushed by the test, two browsers in one test, badges, presence, typing | 122 | 0 |
| [`progressive-enhancement`](apps/progressive-enhancement) | The same forms with and without JavaScript, `fetch` partials, optimistic UI with rollback | 114 | 0 |
| [`inertia-vue`](apps/inertia-vue) | Inertia and Vue: persistent layout, scroll restoration, merge and lazy props, polling, uploads | 117 | 0 |
| [`responsive-mobile`](apps/responsive-mobile) | `<picture>` and `srcset` downloads per width, container queries, tab bar, sheets, reduced motion | 106 | 0 |
| [`localization`](apps/localization) | Five languages with plurals, numbers, and dates checked against `Intl`, translated validation, RTL | 121 | 0 |

`inertia-spa` and `inertia-vue` need their frontends built before their tests: `npm ci && npm run build` in each directory.

### Reliability

The ten newer apps ran at `c095b9f` on an orb. Each suite ran 3 times with the default 8 browsers and 2 times serially with `--test-threads=1`. Then all twenty suites ran at once 3 times, sharing the 8-browser limit. That is 12,857 test passes and no failures. The ignored repros fail on every run, as expected.

| Application | Default (3 runs) | Serial (2 runs) |
| --- | --- | --- |
| `authorization` | 4.4–4.5 s | 28–30 s |
| `account-recovery` | 5.7–5.8 s | 34 s |
| `data-table` | 3.9–4.1 s | 26 s |
| `accessibility` | 6.6–7.1 s | 32–33 s |
| `windows-frames` | 4.0–4.1 s | 24–25 s |
| `realtime` | 13.3–13.8 s | 37 s |
| `progressive-enhancement` | 5.2 s | 33 s |
| `inertia-vue` | 6.5–6.7 s | 45–46 s |
| `responsive-mobile` | 3.4–3.5 s | 16–18 s |
| `localization` | 3.7–4.0 s | 27 s |

All twenty suites at once took 121, 134, and 169 seconds. `realtime` is the slowest of the newer suites because its two-browser tests run one at a time.

The first ten apps ran at `be445a8`, before the fixes for bugs 1 to 7: 3 default runs and 2 serial runs each, and 3 runs of the ten at once, with 9,096 test passes and no failures.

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

Those ten at once took 72, 72, and 101 seconds. `async-content` spends most of its time in deliberate server and timer delays.

## Framework bugs

### Fixed bugs

The first ten apps found these bugs in the framework at `be445a8`. Commits [`678a2ab`](https://github.com/nunomaduro/rust-framework/commit/678a2ab5e61cabbbea9998d7b25ce9ca72c6e307) (bugs 1 to 6) and [`c095b9f`](https://github.com/nunomaduro/rust-framework/commit/c095b9fb0418f308f679fb2f9f6a6b402ad4df14) (bug 7) on `browser-testing` fix them. The newer apps found bugs 8, 11, and 12 at `c095b9f`, which [`7fab8c0`](https://github.com/nunomaduro/rust-framework/commit/7fab8c08c8e50434a26b2815a50a62c1fe50b7b4) (bugs 11 and 12) and [`5dbfd0a`](https://github.com/nunomaduro/rust-framework/commit/5dbfd0abac3c0890a381ae583a01fdea63ac03f0) (bug 8) fix. Each fix has a regression test in the framework, and the apps' tests that reproduced the bugs now run in every suite.

| Bug | Tests here |
| --- | --- |
| 1. `fill` left date, time, color, and range inputs unchanged | `forms-validation` `fields::fill_sets_time_color_and_range_inputs`, `signup::a_birthday_in_the_past_is_accepted`, `signup_rejected::a_birthday_in_the_future_is_rejected` |
| 2. `clear` emptied a React-controlled input without React seeing it | `inertia-spa` `forms::clear_empties_a_react_controlled_field`, `tasks::clearing_the_search_shows_every_task` |
| 3. Text inside a closed `<details>` counted as visible | `dynamic-ui` `panels::a_closed_details_hides_its_content` |
| 4. `attach` couldn't choose several files; `attach_files` now does | `file-uploads` `documents::several_files_upload_in_one_submission` |
| 5. `assert_see_link` and `assert_dont_see_link` matched any element's text | `checkout-wizard` `account::an_unreached_step_is_not_a_link`, `review::the_progress_links_reach_every_finished_step` |
| 6. `back` and `forward` did nothing next to an entry on another origin | `navigation-history` `history::back_from_another_origin` |
| 7. A click failed when the page re-rendered its element after the click found it | `dynamic-ui` `panels::a_click_survives_a_re_render_of_its_element` |
| 8. A click missed a link that wraps across lines | `account-recovery` `verification::the_link_in_the_emails_small_print_verifies_too`, `responsive-mobile` `navigation::the_weather_anchor_clears_the_header_on_a_phone` |
| 11. A click missed an element clipped by a scrolled container or covered by a fixed bar | `inertia-vue` `scroll::clicking_a_bookmark_below_the_sidebars_fold`, `responsive-mobile` `navigation::the_gear_anchor_clears_the_header_on_a_phone`, `navigation::the_weather_anchor_clears_the_header_on_a_phone` |
| 12. Checkbox assertions by label text read the label, so `assert_not_checked` passed on a checked box | `inertia-vue` `settings::a_checked_box_found_by_its_label_is_checked`, `settings::a_checked_box_found_by_its_label_fails_assert_not_checked` |

### Open bugs

The newer apps found these bugs in the framework. They're still open at the pinned commit, [`5dbfd0a`](https://github.com/nunomaduro/rust-framework/commit/5dbfd0abac3c0890a381ae583a01fdea63ac03f0). Each has ignored tests that reproduce it and fail with `cargo test --test browser -- --ignored`. Line numbers are at that commit, under `src/testing/browser/`.

| Bug | Tests here |
| --- | --- |
| 9. A click that starts a download waits 5 seconds, and so does every later click | `data-table` `export::clicking_download_is_as_quick_as_any_click`, `export::a_click_after_exporting_everything_is_quick` |
| 10. A click that closes its own window can hang for 15 seconds | `windows-frames` `popup::closing_with_the_button_1` to `_8` |

#### 9. A click that starts a download waits 5 seconds, and so does every later click

```html
<a href="/orders.csv" download>Download CSV</a>
<a href="/orders/export">Export everything</a> <!-- answers with Content-Disposition: attachment -->
```

`click("Download CSV")` takes 5 seconds. After either click, every later click in the test takes 5 seconds too. `page.js:7` marks a navigation unless `event.downloadRequest` is truthy, but it's `""` for a bare `download` attribute. A link whose response is an attachment starts a navigation that never succeeds or fails, because the document stays. The flag stays set, so `settle` (`mod.rs:1141`) waits until its deadline after every action that may navigate.

Suggested fix: test `event.downloadRequest !== null`, and clear the flag when the browser turns a navigation into a download, which agent-browser can report from CDP's `Browser.downloadWillBegin`. A `download` step that waits for the file would also fill [an API gap](AGENTS.md).

#### 10. A click that closes its own window can hang for 15 seconds

```html
<!-- In a popup opened with window.open -->
<button onclick="window.close()">Close me</button>
```

With several tests running at once, `click("Close me")` sometimes hangs until `COMMAND_TIMEOUT` (`driver.rs:35`, 15 seconds) and fails. agent-browser 0.38.1 alone shows it: 9 of 80 close clicks hung when run in parallel. A command in flight when its tab closes never gets an answer. The framework waits for it in `run_within` (`driver.rs:337`).

Suggested fix: report it to agent-browser. Until it's fixed, the driver could treat a command whose tab closed while it ran as finished, by checking the tab list when a click times out.

### Reporting a new bug

When an app finds a framework bug, add a test that reproduces it with `#[ignore = "framework bug: ...; see README"]`, and describe it here with a minimal repro, the `file:line` in the framework, and a suggested fix. Run ignored tests with `cargo test --test browser -- --ignored`. The fix and its regression test belong in the framework; once it's pinned here, remove the `#[ignore]`.

## Running

Browser tests need `agent-browser` and Chrome headless shell:

```shell
npm i -g agent-browser@0.38.1 && agent-browser install --with-deps
npx --yes @puppeteer/browsers@3.3.3 install chrome-headless-shell@159.0.8154.112 --path ~/.agent-browser/browsers
```

Then run an application's browser tests from its directory with `cargo test --test browser`. For the benchmark, run `benchmarks/browser/setup.sh` once, then `benchmarks/browser/bench.sh` or `scale.sh`.

## CI

`.github/workflows/ci.yml` runs every application's browser tests, one job per application, on each push and pull request, against the pinned commits. Every Monday it runs them against the latest commit of the framework's `browser-testing` branch, so a regression shows up within a week of reaching it.
