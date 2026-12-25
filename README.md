# Laravel for Rust QA

Real applications, end-to-end scenarios, and benchmarks for [Laravel for Rust](https://github.com/nunomaduro/rust-framework). They check that the framework's features work together as users use them, catch regressions before a release, and keep comparisons with other tools reproducible.

A bug this repository finds gets its regression test in the framework itself. This repository holds scenarios and numbers, not a second copy of the framework's tests.

## Layout

| Path | What it holds |
| --- | --- |
| `apps/` | Forty Laravel for Rust applications, each with a browser test suite that stresses a different part of the framework. See [Applications](#applications). |
| `benchmarks/browser/` | The same 60 browser tests in Laravel Dusk, Pest with Playwright, and Laravel for Rust, and the scripts that time them. See its [README](benchmarks/browser/README.md). |

Each Rust application pins the framework to a commit in its `Cargo.toml`. Bump the `rev` there to test a newer commit. All forty pin [`369cdcd`](https://github.com/nunomaduro/rust-framework/commit/369cdcdaf5d9d836fa4c815dae28429bd5dfb0f5).

## Applications

Each application is a real Laravel for Rust app with its own README. Together they hold 3,167 browser tests, written with `app.visit(...)`. Four of them are ignored: each reproduces an [open framework bug](#open-bugs) and fails until the framework has a fix. The tests that reproduced bugs the framework has since fixed run in every suite.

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
| [`windows-frames`](apps/windows-frames) | `target=_blank`, popups and `postMessage`, same-origin, cross-origin, and sandboxed frames | 123 | 0 |
| [`realtime`](apps/realtime) | Server-sent events pushed by the test, two browsers in one test, badges, presence, typing | 122 | 0 |
| [`progressive-enhancement`](apps/progressive-enhancement) | The same forms with and without JavaScript, `fetch` partials, optimistic UI with rollback | 114 | 0 |
| [`inertia-vue`](apps/inertia-vue) | Inertia and Vue: persistent layout, scroll restoration, merge and lazy props, polling, uploads | 117 | 0 |
| [`responsive-mobile`](apps/responsive-mobile) | `<picture>` and `srcset` downloads per width, container queries, tab bar, sheets, reduced motion | 109 | 0 |
| [`localization`](apps/localization) | Five languages with plurals, numbers, and dates checked against `Intl`, translated validation, RTL | 122 | 0 |
| [`multi-tenant`](apps/multi-tenant) | Subdomain and domain routes, a login per tenant, shared and separate cookies, two tenants in one test | 22 | 0 |
| [`booking`](apps/booking) | Fields named `children`, `id`, and `submit`, scripts that declare `navigation` and `history`, date ranges | 18 | 0 |
| [`offline-pwa`](apps/offline-pwa) | A service worker, an offline page, IndexedDB, an update prompt | 15 | 1 |
| [`reverb-chat`](apps/reverb-chat) | Laravel Echo over WebSockets to a Reverb server per test: presence, whispers, `to_others`, reconnection | 15 | 0 |
| [`rich-editor`](apps/rich-editor) | `contenteditable`, shortcuts, mentions, paste, copy buttons, unsaved-changes warnings | 18 | 0 |
| [`design-system`](apps/design-system) | Web components: nested shadow roots, slots, form-associated custom elements | 12 | 0 |
| [`inertia-ssr`](apps/inertia-ssr) | Server-rendered Inertia pages, hydration mismatches, early clicks, the SSR server down, encrypted history | 12 | 0 |
| [`postgres-inventory`](apps/postgres-inventory) | Two people on one record, locks, and transactions, on PostgreSQL and MySQL | 16 | 0 |
| [`strict-security`](apps/strict-security) | Content Security Policy with nonces, Trusted Types, sandboxed pages | 9 | 0 |
| [`kanban-canvas`](apps/kanban-canvas) | Pointer-event drags, auto-scroll, a virtual list, canvas drawing, double-click to edit | 10 | 0 |
| [`https-storefront`](apps/https-storefront) | An `https` `APP_URL`: secure contexts, cookie attributes, HTTP beside HTTPS, `host`, ports, IDN and IP hosts | 56 | 1 |
| [`single-sign-on`](apps/single-sign-on) | Real outside servers: OAuth with PKCE, a popup, `form_post`, cross-origin `fetch` and frames, hosted checkout | 63 | 0 |
| [`spreadsheet`](apps/spreadsheet) | Every kind of key and chord, `with_key_down`, typing key by key, the mouse on a grid, clipboard, undo, focus | 73 | 0 |
| [`seat-map`](apps/seat-map) | SVG shapes, transforms, `click_at`, right, middle, and double clicks, hover, drags, scaled frames | 60 | 0 |
| [`native-dialogs`](apps/native-dialogs) | `confirm`, `prompt`, `alert`, `beforeunload`, modal `<dialog>`, popovers, `inert`, `<details name>` | 70 | 1 |
| [`knowledge-base`](apps/knowledge-base) | What `assert_see` counts as visible text, the source assertions, `page.content()`, titles | 70 | 0 |
| [`invoice-builder`](apps/invoice-builder) | Nested field names, labels, groups by value, option groups, typed inputs, `formaction`, dynamic rows | 52 | 0 |
| [`media-feed`](apps/media-feed) | `wait_for_network_idle` per kind of request, broken-image and smoke assertions, clicks that must scroll | 56 | 0 |
| [`http-edge-cases`](apps/http-edge-cases) | 204s, `mailto:`, downloads, every redirect, error pages, non-HTML documents, streams, caching, range requests | 93 | 0 |
| [`log-viewer`](apps/log-viewer) | Lookups and steps on 20,000 rows, deep and huge DOM shapes, large values, long tests, with time budgets | 65 | 1 |

`inertia-spa`, `inertia-vue`, `reverb-chat`, and `inertia-ssr` need their frontends built before their tests: `npm ci && npm run build` in each directory.

### Reliability

All forty apps ran once on an orb at [`369cdcd`](https://github.com/nunomaduro/rust-framework/commit/369cdcdaf5d9d836fa4c815dae28429bd5dfb0f5), one suite after another with the default 8 browsers. That is 3,163 test passes and no failures. The ignored repros were left out. This commit has had no serial runs and no runs of every suite at once. The runs below are at older commits.

The ten newest apps ran on an orb at [`450efaf`](https://github.com/nunomaduro/rust-framework/commit/450efafcdb082517d72923e62557a4781a0b9c04), with no framework fix applied. Each suite ran 3 times with the default 8 browsers and once serially with `--test-threads=1`. Then the ten suites ran at once 3 times, sharing the 8-browser limit, in 94, 98, and 107 seconds. That is 4,116 test passes and no failures. The 70 ignored repros fail on every run, as expected.

| Application | Default (3 runs) | Serial (1 run) |
| --- | --- | --- |
| `https-storefront` | 7.9–8.5 s | 24 s |
| `single-sign-on` | 7.9–8.4 s | 36 s |
| `spreadsheet` | 6.6–6.7 s | 30 s |
| `seat-map` | 6.9–7.1 s | 27 s |
| `native-dialogs` | 9.8–10.0 s | 52 s |
| `knowledge-base` | 7.1–7.2 s | 30 s |
| `invoice-builder` | 8.2–8.6 s | 51 s |
| `media-feed` | 17.8–18.1 s | 88 s |
| `http-edge-cases` | 19.8–19.9 s | 83 s |
| `log-viewer` | 36.5–38.6 s | 245 s |

`log-viewer` is the slowest because its pages hold 20,000 rows. `media-feed` and `http-edge-cases` come next because their servers delay responses on purpose. A test that times a step visits a page first, because a test's first `visit` also waits for a free browser when suites run at once.

The ten apps before them ran on an orb at [`36534b3`](https://github.com/nunomaduro/rust-framework/commit/36534b321cc3cfb0bcb3331e2011b438ad6a79a5) with the fixes for the bugs they found. Each suite ran 3 times with the default 8 browsers and once serially with `--test-threads=1`, with no failures.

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

The ten apps before those ran at `c095b9f` on an orb. Each suite ran 3 times with the default 8 browsers and 2 times serially with `--test-threads=1`. Then the twenty suites of that time ran at once 3 times, sharing the 8-browser limit. That is 12,857 test passes and no failures. The ignored repros fail on every run, as expected.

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

Those twenty suites at once took 121, 134, and 169 seconds. `realtime` is the slowest of those suites because its two-browser tests run one at a time.

The first ten apps ran at `be445a8`, before the fixes for the bugs they found: 3 default runs and 2 serial runs each, and 3 runs of the ten at once, with 9,096 test passes and no failures.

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

### Open bugs

These four bugs are open at [`369cdcd`](https://github.com/nunomaduro/rust-framework/commit/369cdcdaf5d9d836fa4c815dae28429bd5dfb0f5) on `browser-testing-native`. The tests that reproduce them are ignored, and fail when run with `--ignored`. Paths are in the framework's `src/testing/browser/`.

**1. A URL whose host ends with a dot goes to the real network.** `app.visit("https://shop.test./")` fails with `net::ERR_SOCKS_CONNECTION_FAILED`, while `.host("shop.test.")` opens it. `navigate` and a click on a link to such a host fail too. `Site::answers` at `site.rs:37` compares the host with its dot. Strip one dot from the end first: with `let host = host.strip_suffix('.').unwrap_or(host);` at the top of `answers`, the test and the rest of the suite pass. The patterns in `self.hosts` need the same, for `.host("admin.example.com.")`. Test: `https-storefront` `hosts::a_url_whose_host_ends_with_a_dot_reaches_the_shop`.

**2. A lookup by text overflows the stack beside a deep hidden tree.** `assert_button_enabled("Expand spans")` fails with "RangeError: Maximum call stack size exceeded" beside a hidden tree 12,000 levels deep. `textOf` at `page.js:76` calls itself for each level, and a lookup by text walks hidden trees too. It got worse since [`450efaf`](https://github.com/nunomaduro/rust-framework/commit/450efafcdb082517d72923e62557a4781a0b9c04): in a page with only a button and the tree, `press` overflows at 6,000 levels, where it took 1.9 seconds before. At 4,500 levels it takes 4.7 seconds, up from 1.2, and at 1,500 it takes 0.6, up from 0.2. The time grows with the square of the depth, because `byText` normalizes the whole text of every level. Most of the slowdown comes from `edgeOf` at `page.js:70`, which marks where each block starts and ends, so `readings` has every level's text searched twice: beside 3,000 levels, `assert_dont_see_in` takes 3.0 seconds with the marks and 1.3 without them. On GitHub's runners this can put `shapes::collapsed_spans_1_500_deep_are_searched` and `shapes::collapsed_spans_3_000_deep_are_searched` over their time budgets: they failed in one of two CI runs. Walk the tree with a stack of its own, from the top, and descend only into children whose text holds the needle. Test: `log-viewer` `shapes::a_button_is_found_by_its_text_beside_collapsed_spans_12_000_deep`.

**3. `fill` and `select` fail when taking the focus from another field opens a dialog.** With `<input id="a" onchange="confirm('Keep it?')"><input id="b">`, `type_in_slowly("a", "hi").fill("b", "there").assert_dialog_opened("Keep it?")` fails at `fill` with "a JavaScript confirm dialog is blocking the page". `select`, `execute`, and `fill` can now open a dialog themselves, through `Driver::changed`, but the `locate` call at `page.rs:357` moves the focus before that, outside of `changed`. Let the step end there when `locate` opens a dialog. No fix was tried. Test: `native-dialogs` `openers::leaving_a_field_that_asks_leaves_its_dialog_to_the_next_step`.

**4. A page that a reload replaces while offline can still reach the application.** After `offline()`, `refresh()` makes Chrome fire `online` on the old page while `navigator.onLine` is still `false`, and a request from that listener reaches the application. Plain Chrome 159 does this over the DevTools protocol too, in 40 of 40 reloads, so `Network.emulateNetworkConditions` alone can't keep a visit offline. An app that sends its waiting changes on `online`, as offline apps do, sends them during the reload. The proxy sees every request, so let it drop them while the visit is offline: with a check of `Visit::is_offline` around the service in `Proxy::serve` at `proxy.rs:109` that returns an error, the test passes, and so does the rest of the suite. The framework's own tests weren't run with it. Test: `offline-pwa` `notes::a_page_that_reloads_offline_sends_nothing`.

### Reporting a new bug

When an app finds a framework bug, add a test that reproduces it with `#[ignore = "framework bug: ...; see README"]`, and describe it here with a minimal repro, the `file:line` in the framework, and a suggested fix. Run ignored tests with `cargo test --test browser -- --ignored`. The fix and its regression test belong in the framework; once it's pinned here, remove the `#[ignore]`, delete the bug's entry, and renumber the rest. The list holds only open bugs, so its last number is their count.

## Running

Browser tests need Chrome headless shell:

```shell
npx --yes @puppeteer/browsers@3.3.3 install chrome-headless-shell@159.0.8154.112 --path ~/.laravel/browsers
```

Then run an application's browser tests from its directory with `cargo test --test browser`. `postgres-inventory` also needs PostgreSQL and MySQL, which its README starts, and `inertia-ssr` needs Node. For the benchmark, run `benchmarks/browser/setup.sh` once, then `benchmarks/browser/bench.sh` or `scale.sh`.

## CI

`.github/workflows/ci.yml` runs every application's browser tests, one job per application, on each push and pull request, against the pinned commits. The job of `postgres-inventory` also starts PostgreSQL and MySQL. Every Monday it runs them against the latest commit of the framework's `browser-testing-native` branch, so a regression shows up within a week of reaching it.
