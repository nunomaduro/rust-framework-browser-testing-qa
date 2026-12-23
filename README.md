# Laravel for Rust QA

Real applications, end-to-end scenarios, and benchmarks for [Laravel for Rust](https://github.com/nunomaduro/rust-framework). They check that the framework's features work together as users use them, catch regressions before a release, and keep comparisons with other tools reproducible.

A bug this repository finds gets its regression test in the framework itself. This repository holds scenarios and numbers, not a second copy of the framework's tests.

## Layout

| Path | What it holds |
| --- | --- |
| `apps/` | Thirty Laravel for Rust applications, each with a browser test suite that stresses a different part of the framework. See [Applications](#applications). |
| `benchmarks/browser/` | The same 60 browser tests in Laravel Dusk, Pest with Playwright, and Laravel for Rust, and the scripts that time them. See its [README](benchmarks/browser/README.md). |

Each Rust application pins the framework to a commit in its `Cargo.toml`. Bump the `rev` there to test a newer commit.

## Applications

Each application is a real Laravel for Rust app with its own README. Together they hold 2,510 browser tests, written with `app.visit(...)`. None are ignored. The tests that reproduced [framework bugs](#framework-bugs) run in every suite, because the framework has a fix for each.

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
| [`data-table`](apps/data-table) | Sorting, filters, an indeterminate select-all, inline edits, column toggles, CSV downloads, a `Blob` export | 111 | 0 |
| [`accessibility`](apps/accessibility) | Skip link, focus traps, roving `tabindex`, menu button, combobox, live regions, keyboard-only forms | 129 | 0 |
| [`windows-frames`](apps/windows-frames) | `target=_blank`, popups and `postMessage`, same-origin, cross-origin, and sandboxed frames | 128 | 0 |
| [`realtime`](apps/realtime) | Server-sent events pushed by the test, two browsers in one test, badges, presence, typing | 122 | 0 |
| [`progressive-enhancement`](apps/progressive-enhancement) | The same forms with and without JavaScript, `fetch` partials, optimistic UI with rollback | 114 | 0 |
| [`inertia-vue`](apps/inertia-vue) | Inertia and Vue: persistent layout, scroll restoration, merge and lazy props, polling, uploads | 117 | 0 |
| [`responsive-mobile`](apps/responsive-mobile) | `<picture>` and `srcset` downloads per width, container queries, tab bar, sheets, reduced motion | 106 | 0 |
| [`localization`](apps/localization) | Five languages with plurals, numbers, and dates checked against `Intl`, translated validation, RTL | 121 | 0 |
| [`multi-tenant`](apps/multi-tenant) | Subdomain and domain routes, a login per tenant, shared and separate cookies, two tenants in one test | 23 | 0 |
| [`booking`](apps/booking) | Fields named `children`, `id`, and `submit`, scripts that declare `navigation` and `history`, date ranges | 18 | 0 |
| [`offline-pwa`](apps/offline-pwa) | A service worker, an offline page, IndexedDB, an update prompt | 13 | 0 |
| [`reverb-chat`](apps/reverb-chat) | Laravel Echo over WebSockets to a Reverb server per test: presence, whispers, `to_others`, reconnection | 15 | 0 |
| [`rich-editor`](apps/rich-editor) | `contenteditable`, shortcuts, mentions, paste, copy buttons, unsaved-changes warnings | 19 | 0 |
| [`design-system`](apps/design-system) | Web components: nested shadow roots, slots, form-associated custom elements | 12 | 0 |
| [`inertia-ssr`](apps/inertia-ssr) | Server-rendered Inertia pages, hydration mismatches, early clicks, the SSR server down, encrypted history | 12 | 0 |
| [`postgres-inventory`](apps/postgres-inventory) | Two people on one record, locks, and transactions, on PostgreSQL and MySQL | 16 | 0 |
| [`strict-security`](apps/strict-security) | Content Security Policy with nonces, Trusted Types, sandboxed pages | 9 | 0 |
| [`kanban-canvas`](apps/kanban-canvas) | Pointer-event drags, auto-scroll, a virtual list, canvas drawing, double-click to edit | 10 | 0 |

`inertia-spa`, `inertia-vue`, `reverb-chat`, and `inertia-ssr` need their frontends built before their tests: `npm ci && npm run build` in each directory.

### Reliability

The ten newest apps ran on an orb at [`36534b3`](https://github.com/nunomaduro/rust-framework/commit/36534b321cc3cfb0bcb3331e2011b438ad6a79a5) with the fixes for bugs 13 to 20. Each suite ran 3 times with the default 8 browsers and once serially with `--test-threads=1`, with no failures.

| Application | Default (3 runs) | Serial (1 run) |
| --- | --- | --- |
| `multi-tenant` | 6.0–6.1 s | 14 s |
| `booking` | 0.9 s | 4.2 s |
| `offline-pwa` | 1.6–1.7 s | 4.7 s |
| `reverb-chat` | 2.6–2.7 s | 7.7 s |
| `rich-editor` | 1.5–1.6 s | 4.3 s |
| `design-system` | 5.4–5.5 s | 7.0 s |
| `inertia-ssr` | 2.2 s | 8.7 s |
| `postgres-inventory` | 1.1–1.4 s | 5.2 s |
| `strict-security` | 0.8–0.9 s | 2.9 s |
| `kanban-canvas` | 1.5–1.6 s | 4.7 s |

The ten apps before them ran at `c095b9f` on an orb. Each suite ran 3 times with the default 8 browsers and 2 times serially with `--test-threads=1`. Then all twenty suites ran at once 3 times, sharing the 8-browser limit. That is 12,857 test passes and no failures. The ignored repros fail on every run, as expected.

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

All twenty suites at once took 121, 134, and 169 seconds. `realtime` is the slowest of those suites because its two-browser tests run one at a time.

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

The first ten apps found these bugs in the framework at `be445a8`. Commits [`0a9e80e`](https://github.com/nunomaduro/rust-framework/commit/0a9e80ece0712ee673f126118150b97aae723728) (bugs 1 to 6) and [`11b898f`](https://github.com/nunomaduro/rust-framework/commit/11b898f8438fa7e46335362edb9bd9872dd83907) (bug 7) on `browser-testing` fix them. The newer apps found bugs 8 to 12 at `c095b9f`, which [`bb2c835`](https://github.com/nunomaduro/rust-framework/commit/bb2c835079f9c1f923c101eb3191b23058de350c) (bugs 11 and 12), [`1130f7f`](https://github.com/nunomaduro/rust-framework/commit/1130f7fbc3a07c6867ebd08853647c6c088e25f8) (bug 8), and [`2e4f449`](https://github.com/nunomaduro/rust-framework/commit/2e4f449fc1066294bfabce1780eaace9db278391) (bugs 9 and 10) fix. The ten newest apps cover bugs 13 to 20, which [`ab7089c`](https://github.com/nunomaduro/rust-framework/commit/ab7089cf32a07979a163a7818e989dba6970935f) (bug 15), [`3be8f95`](https://github.com/nunomaduro/rust-framework/commit/3be8f95e825d6b503c4cd147703c90b5875f5062) (bugs 13, 14, and 16 to 19), and [`8de786f`](https://github.com/nunomaduro/rust-framework/commit/8de786f378451bac6326fe0e1fb075660029e18e) (bug 20) on `browser-testing-native` fix. Each fix has a regression test in the framework, and the apps' tests that reproduced the bugs now run in every suite.

| Bug | Tests here |
| --- | --- |
| 1. `fill` left date, time, color, and range inputs unchanged | `forms-validation` `fields::fill_sets_time_color_and_range_inputs`, `signup::a_birthday_in_the_past_is_accepted`, `signup_rejected::a_birthday_in_the_future_is_rejected` |
| 2. `clear` emptied a React-controlled input without React seeing it | `inertia-spa` `forms::clear_empties_a_react_controlled_field`, `tasks::clearing_the_search_shows_every_task` |
| 3. Text inside a closed `<details>` counted as visible | `dynamic-ui` `panels::a_closed_details_hides_its_content` |
| 4. `attach` couldn't choose several files; it now takes a list of them | `file-uploads` `documents::several_files_upload_in_one_submission` |
| 5. `assert_see_link` and `assert_dont_see_link` matched any element's text | `checkout-wizard` `account::an_unreached_step_is_not_a_link`, `review::the_progress_links_reach_every_finished_step` |
| 6. `back` and `forward` did nothing next to an entry on another origin | `navigation-history` `history::back_from_another_origin` |
| 7. A click failed when the page re-rendered its element after the click found it | `dynamic-ui` `panels::a_click_survives_a_re_render_of_its_element` |
| 8. A click missed a link that wraps across lines | `account-recovery` `verification::the_link_in_the_emails_small_print_verifies_too`, `responsive-mobile` `navigation::the_weather_anchor_clears_the_header_on_a_phone` |
| 9. A click that started a download waited 5 seconds, and so did every later click | `data-table` `export::clicking_download_is_as_quick_as_any_click`, `export::a_click_after_exporting_everything_is_quick` |
| 10. A click that closed its own window could hang for 15 seconds | `windows-frames` `popup::closing_with_the_button_1` to `_8`, and every test that closes the helper |
| 11. A click missed an element clipped by a scrolled container or covered by a fixed bar | `inertia-vue` `scroll::clicking_a_bookmark_below_the_sidebars_fold`, `responsive-mobile` `navigation::the_gear_anchor_clears_the_header_on_a_phone`, `navigation::the_weather_anchor_clears_the_header_on_a_phone` |
| 12. Checkbox assertions by label text read the label, so `assert_not_checked` passed on a checked box | `inertia-vue` `settings::a_checked_box_found_by_its_label_is_checked`, `settings::a_checked_box_found_by_its_label_fails_assert_not_checked` |
| 13. A form field named after a property of its form, such as `children`, broke text lookups | `booking` `form::a_family_books_at_once`, `form::assertions_read_the_form_itself` |
| 14. A page's own `navigation`, `history`, or `Map` broke steps, and `back` and `forward` ignored a move that failed | `booking`, every test in `scripts` |
| 15. Service workers and shared workers never started | `offline-pwa`, every test |
| 16. The text of a label included the options of the select inside it | `booking`, every test in `scripts` |
| 17. Typing at the end of rich text turned off a style that was just turned on, such as bold | `rich-editor` `editing::shortcuts_format_save_and_undo` |
| 18. Text that no slot of a shadow root takes counted as visible, and so did the default text of a filled slot | `design-system` `gallery::content_without_a_slot_isnt_seen`, `gallery::a_filled_slot_hides_its_default` |
| 19. A disabled web component counted as enabled, so `press` clicked it and nothing happened | `design-system` `gallery::tabs_show_one_panel`, `gallery::a_disabled_component_cant_be_pressed`, `booking::a_fieldset_disables_components` |
| 20. After a click, a key press, `back`, or `forward` opened a page, the next step could run before that page's `defer` and module scripts | `rich-editor` `clipboard::a_copied_article_pastes_as_text`, which failed in one run without the fix |

### Open bugs

None are open at the pinned commit, [`6ca2058`](https://github.com/nunomaduro/rust-framework/commit/6ca2058413cc2f1f7bad71d9b34c82fab755a84c) on `browser-testing-native`.

### Reporting a new bug

When an app finds a framework bug, add a test that reproduces it with `#[ignore = "framework bug: ...; see README"]`, and describe it here with a minimal repro, the `file:line` in the framework, and a suggested fix. Run ignored tests with `cargo test --test browser -- --ignored`. The fix and its regression test belong in the framework; once it's pinned here, remove the `#[ignore]`.

## Running

Browser tests need Chrome headless shell:

```shell
npx --yes @puppeteer/browsers@3.3.3 install chrome-headless-shell@159.0.8154.112 --path ~/.laravel/browsers
```

Then run an application's browser tests from its directory with `cargo test --test browser`. `postgres-inventory` also needs PostgreSQL and MySQL, which its README starts, and `inertia-ssr` needs Node. For the benchmark, run `benchmarks/browser/setup.sh` once, then `benchmarks/browser/bench.sh` or `scale.sh`.

## CI

`.github/workflows/ci.yml` runs every application's browser tests, one job per application, on each push and pull request, against the pinned commits. The job of `postgres-inventory` also starts PostgreSQL and MySQL. Every Monday it runs them against the latest commit of the framework's `browser-testing-native` branch, so a regression shows up within a week of reaching it.
