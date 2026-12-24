# Laravel for Rust QA

Real applications, end-to-end scenarios, and benchmarks for [Laravel for Rust](https://github.com/nunomaduro/rust-framework). They check that the framework's features work together as users use them, catch regressions before a release, and keep comparisons with other tools reproducible.

A bug this repository finds gets its regression test in the framework itself. This repository holds scenarios and numbers, not a second copy of the framework's tests.

## Layout

| Path | What it holds |
| --- | --- |
| `apps/` | Forty Laravel for Rust applications, each with a browser test suite that stresses a different part of the framework. See [Applications](#applications). |
| `benchmarks/browser/` | The same 60 browser tests in Laravel Dusk, Pest with Playwright, and Laravel for Rust, and the scripts that time them. See its [README](benchmarks/browser/README.md). |

Each Rust application pins the framework to a commit in its `Cargo.toml`. Bump the `rev` there to test a newer commit. The ten newest apps pin [`450efaf`](https://github.com/nunomaduro/rust-framework/commit/450efafcdb082517d72923e62557a4781a0b9c04), and the thirty before them pin [`6ca2058`](https://github.com/nunomaduro/rust-framework/commit/6ca2058413cc2f1f7bad71d9b34c82fab755a84c).

## Applications

Each application is a real Laravel for Rust app with its own README. Together they hold 3,168 browser tests, written with `app.visit(...)`. 70 of them, all in the ten newest apps, are ignored: each reproduces an [open framework bug](#open-bugs) and fails until the framework has a fix. The tests that reproduced bugs the framework has since fixed run in every suite.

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
| [`https-storefront`](apps/https-storefront) | An `https` `APP_URL`: secure contexts, cookie attributes, HTTP beside HTTPS, `host`, ports, IDN and IP hosts | 55 | 5 |
| [`single-sign-on`](apps/single-sign-on) | Real outside servers: OAuth with PKCE, a popup, `form_post`, cross-origin `fetch` and frames, hosted checkout | 64 | 2 |
| [`spreadsheet`](apps/spreadsheet) | Every kind of key and chord, `with_key_down`, typing key by key, the mouse on a grid, clipboard, undo, focus | 73 | 4 |
| [`seat-map`](apps/seat-map) | SVG shapes, transforms, `click_at`, right, middle, and double clicks, hover, drags, scaled frames | 60 | 9 |
| [`native-dialogs`](apps/native-dialogs) | `confirm`, `prompt`, `alert`, `beforeunload`, modal `<dialog>`, popovers, `inert`, `<details name>` | 69 | 12 |
| [`knowledge-base`](apps/knowledge-base) | What `assert_see` counts as visible text, the source assertions, `page.content()`, titles | 70 | 15 |
| [`invoice-builder`](apps/invoice-builder) | Nested field names, labels, groups by value, option groups, typed inputs, `formaction`, dynamic rows | 52 | 7 |
| [`media-feed`](apps/media-feed) | `wait_for_network_idle` per kind of request, broken-image and smoke assertions, clicks that must scroll | 57 | 4 |
| [`http-edge-cases`](apps/http-edge-cases) | 204s, `mailto:`, downloads, every redirect, error pages, non-HTML documents, streams, caching, range requests | 93 | 9 |
| [`log-viewer`](apps/log-viewer) | Lookups and steps on 20,000 rows, deep and huge DOM shapes, large values, long tests, with time budgets | 65 | 3 |

`inertia-spa`, `inertia-vue`, `reverb-chat`, and `inertia-ssr` need their frontends built before their tests: `npm ci && npm run build` in each directory.

### Reliability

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

The ten newest apps found these 42 bugs at [`450efaf`](https://github.com/nunomaduro/rust-framework/commit/450efafcdb082517d72923e62557a4781a0b9c04) on `browser-testing-native`. The tests that reproduce them are ignored, and fail when run with `--ignored`. Paths are in the framework's `src/testing/browser/`. No fix was tried in the framework. Where a fix was checked another way, the entry says how. The README of each app says more about its own bugs.

#### Navigation

**1. After a click starts a navigation that opens no page, that click and every later click on the page wait 5 seconds.** A page has `<a id="ping" href="/ping">Ping</a><button id="plain">Plain</button>`, and `/ping` answers `204`. `click("#ping")` takes 5 seconds, and so does each `click("#plain")` after it. The same goes for a `205`, a form whose POST answers `204`, a `mailto:` or `tel:` link, a link with an unknown scheme, and a redirect to `mailto:`. The `navigate` listener at `page.js:18` sets `state.navigating`, and nothing clears it when no document commits, so `settle` at `page.rs:474` uses its whole deadline after every step that may navigate. Chrome reports the dropped request with `Network.loadingFailed`, `net::ERR_ABORTED`, and `canceled: true`: record that for the main document's latest request in `visit.rs`, as `download_began` records a download, and let `settle` end on it. Tests: `http-edge-cases`, seven in `uncommitted`, `redirects::a_redirect_to_a_mailto_address_leaves_the_page_as_it_is`, and `contact::a_visitor_tries_the_links_writes_a_message_and_acknowledges`.

**2. `forward` with nowhere to go waits 5 seconds once the tab's history holds a page of another origin.** `visit("/")`, a click on a link to `http://127.0.0.1:<port>/`, then `forward()` takes 5 seconds and passes. Within one origin it takes 3 milliseconds. `traverse` at `page.js:379` can't tell whether an entry of another origin lies ahead, so it calls `history.go(1)`, and `go` at `page.rs:458` retries until its deadline and drops the failure. Ask the browser with `Page.getNavigationHistory`, and do nothing when `currentIndex + delta` is out of range. Test: `single-sign-on` `history::forward_on_the_newest_page_returns_at_once_after_acme_id`.

**3. A click in a frame that replaces the page around it, or removes the frame, waits 5 seconds.** `<iframe id="f" src="/inner">`, where `/inner` has `<a href="/next" target="_top">Leave</a>`: `within_frame("#f", |frame| frame.press("Leave"))` takes 5 seconds. `settle` at `page.rs:474` keeps asking the frame's page, and `evaluate` at `driver.rs:571` answers "the frame is still loading" until the deadline. Stop waiting when the frame is detached or the top document changed. Test: `seat-map` `transforms::a_link_in_a_frame_that_opens_the_page_around_it_is_quick`.

#### Typing and keys

**4. A step on a field that can't take the focus acts somewhere else.** With `<input id="live" autofocus><div inert><input id="dead" value="old"></div>`, `fill("#dead", "ghost")` passes, empties `#dead`, and leaves "ghost" in `#live`. `append`, `type_in_slowly`, and `keys` type into `#live` too, and `select` changes an inert `<select>`. A field behind a modal `<dialog>` does the same: the text goes to the field inside the dialog. `setValue`, `select`, `focus`, and `caretToEnd` (`page.js:428`, `456`, `465`, `478`) call `focus()` and never check that the element took it, and the driver then sends the text to whatever has the focus. After `focus()`, fail unless the element is its root's `activeElement`, and keep allowing `keys` on an element that is never focusable, such as `:is(body)`. Tests: `native-dialogs`, ten in `inert`.

**5. `fill` empties the field and sends an `input` event before it types.** With `<input id="a" maxlength="3"><input id="b" maxlength="4">` and a script that focuses `a` when `b` becomes empty, `fill("b", "2027")` passes with `202` in `a` and nothing in `b`. No typing sends an `input` event with an empty value to an empty field. The cause is `setValue` at `page.js:436`. Select the contents and let the inserted text replace the selection. Test: `invoice-builder` `values::fill_types_into_a_box_that_hands_the_focus_back_when_its_emptied`.

**6. `keys` sends a character without a US key as inserted text, which can land in another field.** With `<input id="name" value="abc"><div id="cell" tabindex="0">`, `keys("#name", "End").keys("#cell", "é")` gives `#cell` no `keydown` or `keyup`, and `#name` becomes `abcé` and takes the focus back. `press` at `keyboard.rs:233` returns `Input.insertText`, which Chrome applies to the frame's last caret. Send `Input.dispatchKeyEvent` with `key` and `text` set to the character: a raw CDP script showed that it fires `keydown`, `beforeinput`, `input`, and `keyup` on the focused element for `é`, `預`, and `🎉`. Test: `spreadsheet` `keys::a_character_without_a_key_starts_an_edit_as_any_other`.

**7. `keys` inserts `"\n"` and `"\t"` as text.** `keys("#name", ["\t", "x"])` leaves a tab character in an `<input>`, and `keys("#notes", "\n")` sends no `Enter` key, where `type_in_slowly` presses Enter and Tab (`page.rs:405`). `Key::find` at `keyboard.rs:79` has no key for them. Map them to Enter and Tab there. Test: `spreadsheet` `keys::a_newline_given_to_keys_is_enter_and_a_tab_is_tab`.

**8. The `ContextMenu` key and `Shift+F10` never fire `contextmenu`.** `keys("#cell", "ContextMenu")` sends the key events and no `contextmenu`. `Key::event` at `keyboard.rs:162` sends every key as `keyDown`, and Chrome opens the menu only for `rawKeyDown`. Send `rawKeyDown` for a key without text, as Puppeteer and Playwright do: a raw CDP script showed that it fires `contextmenu` and leaves the other keys as they are. Tests: `spreadsheet` `keys::the_menu_key_opens_the_context_menu` and `keys::shift_f10_opens_the_context_menu`.

**9. `select`, `execute`, and `fill` fail when they open a dialog.** With `<select id="access" onchange="confirm('Turn it on?')">`, `select("#access", "On").assert_dialog_opened("Turn it on?")` fails at `select` with "a JavaScript confirm dialog is blocking the page". A click or a key that opens the same dialog passes. `Driver::call` at `driver.rs:101` fails every command once a dialog opens, where `Driver::input` at `driver.rs:120` takes the dialog as the end of its events. Let `select`, `execute`, and `setValue` end the same way. Tests: `native-dialogs` `modal::choosing_an_option_that_asks_first_opens_its_dialog` and `openers::a_script_that_opens_a_dialog_leaves_it_to_the_next_step`.

**10. `fill` takes seconds for a value of a few thousand lines.** In a `<textarea>`, `fill` takes 0.4 seconds for 500 lines, 1.5 for 1,000, 6 for 2,000, and 14 for 3,000. At 4,000 lines it fails with "Chrome didn't answer `Input.insertText` within 15s". One line of 320 KB takes 0.08 seconds. `setValue` at `page.js:434` leaves the text to `Input.insertText`, which Chrome handles one line break at a time. Set a value that has line breaks with `setRangeText` and an `input` event, which wrote 20,000 lines in 0.02 seconds. Test: `https-storefront` `load::a_list_of_four_thousand_lines_fills_a_text_area`.

#### Finding elements

**11. A field step uses the first element with the label's text, even when it isn't a field.** With `<h2>Notes</h2><label>Notes <textarea name="n"></textarea></label>`, `fill("Notes", "Hi")` fails with "the element isn't an input or text area". `select`, `check`, and `assert_value` fail the same way, and `assert_enabled("Notes")` passes on the heading. `targets` at `page.js:247` and `field` at `page.js:340` take the first match. For a field, prefer the matches whose control is a field. Test: `invoice-builder` `finding::the_label_of_every_row_finds_the_first_row`.

**12. A step and an assertion choose different elements for one selector.** With `<form style="display:none"><input name="q"></form><form><input name="q"></form>`, `fill("q", "acme")` fills the shown input, and `assert_value("q", "acme")` then fails with "it has ``". Steps use the first usable match (`usable`, `page.js:256`), and assertions the first match of all (`field`, `page.js:340`). Make `field` prefer the first visible match, as `shownButton` does. Test: `invoice-builder` `finding::an_assertion_reads_the_field_that_the_step_filled`.

**13. `assert_radio_not_selected` passes on an element that isn't a radio button.** With radio buttons named `terms` inside `<fieldset id="terms">`, `assert_radio_not_selected("terms")` passes while one is selected, because the id wins over the name. `radioNotSelected` at `page.js:535` never checks the element's type. Fail when no match is a radio button. Test: `invoice-builder` `groups::a_selected_radio_button_fails_assert_radio_not_selected_by_the_groups_name`.

**14. `check` and `uncheck` by the label of a disabled checkbox pass and change nothing.** With `<label><input type="checkbox" disabled> Reverse charge</label>`, `check("Reverse charge")` passes and the box stays unchecked, where `check("#id")` fails with "isn't visible and enabled". `Check`, `Uncheck`, and `Radio` have the target `element` (`action.rs:58`), so `page.js:228` tests the label. Also require that the label's control isn't disabled. Test: `invoice-builder` `groups::checking_a_disabled_checkbox_by_its_label_fails`.

**15. `check` by a label's text clicks a link inside the label.** With `<label><input type="checkbox"> Agreed to <a href="/terms">the terms of payment</a></label>`, `check("Agreed to the terms of payment")` passes, the page is `/terms`, and the box is unchecked. `set_checked` at `driver.rs:440` clicks the middle of the label, and `reaches` at `page.js:301` accepts a hit on the link. Click the label's control when it has a box. Test: `invoice-builder` `groups::checking_by_a_label_with_a_link_in_it_checks_the_box`.

**16. A value narrows only the last part of a selector list.** `assert_not_checked(("[name='taxes[]'], [name='fees[]']", "city"))` reads the first tax, whatever its value. `find` at `page.js:117` writes `selector + [value=…]`. Write `:is(selector)[value=…]`. Test: `invoice-builder` `groups::a_value_narrows_every_part_of_a_selector_list`.

**17. `assert_see_link` with a CSS selector passes for an element that isn't a link.** `assert_see_link("#section-stalls")` passes for `<path id="section-stalls">`, and `assert_dont_see_link` fails for it. `links` at `page.js:211` returns whatever a CSS or `@name` selector finds. Keep the elements that match `a, [role=link]`. Test: `seat-map` `shapes::a_shape_that_isnt_a_link_isnt_seen_as_one`.

**18. A link or button that holds hidden text isn't found by the text it shows.** With `<a href="/glossary">Glossary<span hidden>Updated</span></a>`, `click("Glossary")` fails with "no element matches" and `assert_see_link("Glossary")` fails. `find` at `page.js:127` and `links` at `page.js:214` compare the text with its hidden part. Compare the shown text first. Test: `knowledge-base` `contents::a_link_with_a_hidden_badge_is_found_by_the_text_it_shows`.

**19. The text of an element includes the `<title>` and `<desc>` of an SVG inside it.** With `<button><svg><title>Bin</title>…</svg> Clear basket</button>`, `press("Clear basket")` fails with "no element matches". `skipped` at `page.js:49` leaves them out of the elements that `textOf` skips. Add `svg title, svg desc, svg metadata`. Tests: `seat-map` `shapes::a_button_with_a_titled_icon_is_pressed_by_its_label` and `shapes::a_link_with_a_title_is_seen_by_its_text`.

#### What counts as visible text

**20. Text on both sides of a `<br>`, a block, or a table cell reads as one word.** `<address>Lantern Labs GmbH<br>Torstraße 49</address>` isn't seen as "GmbH Torstraße", and is seen as "GmbHTorstraße". `<td>Ada Okafor</td><td>Support lead</td>` isn't seen as "Ada Okafor Support lead", and neither are `<li>`s and `<div>`s with no whitespace between their tags. `textOf` at `page.js:75` joins the values of text nodes and adds nothing between them. Add a space for a `<br>` and around an element whose `display` isn't inline. Tests: `knowledge-base` `lines::a_line_break_separates_the_lines_of_a_minified_address` and `lines::minified_cells_items_and_blocks_are_separate_words`.

**21. A character that shows nothing splits the word around it.** `evalu&shy;ation` isn't seen as "evaluation", a zero-width non-joiner or a direction mark splits a word too, and a zero-width space reads as a space. `normalize` at `page.js:48` knows only whitespace and U+200B. Remove `[\u00ad\u200b-\u200f\u2060\ufeff]` before it collapses whitespace. Test: `knowledge-base` `characters::characters_that_show_nothing_dont_split_a_word`.

**22. Text isn't found by its letters when their case or form differs beyond ASCII.** `e` with U+0301 isn't seen as "é". "ΚΟΣ" isn't seen in "ΚΟΣΜΟΣ", because `toLowerCase` gives the needle a final "ς". "Große Straße" under `text-transform: uppercase` isn't seen as "GROSSE STRASSE", and "ﬁnal" isn't seen as "final". `byText` at `page.js:87` lowers both sides and never brings them to one Unicode form. Compare `normalize('NFC').toUpperCase()` on both sides, which gave the right answer for all four in Node. Tests: `knowledge-base` `characters::a_decomposed_accent_reads_as_its_letter`, `characters::a_part_of_a_greek_word_in_capitals_is_found`, and `characters::text_is_found_by_the_letters_it_shows`.

**23. Fallback text counts as visible, and a text area shows its first text for ever.** The text inside `<canvas>`, `<video>`, `<audio>`, `<iframe>`, a loaded `<object>`, `<meter>`, and `<progress>` passes `assert_see`, though the browser draws the figure instead. A `<textarea>`'s first text passes `assert_see` after `fill` replaced it, and the new text doesn't. `textOf` at `page.js:73` takes every text node of an element that has a box. Count a text node only when its range has client rects, as `hasShownText` at `page.js:154` does: all of these have none. Tests: `knowledge-base` `figures::fallback_text_isnt_seen_while_its_figure_shows` and `figures::a_text_area_doesnt_show_text_that_was_replaced`.

**24. Text with `opacity: 0` counts as visible.** `<p style="opacity: 0">Copied to clipboard</p>` passes `assert_see`. `isRemoved` and `hasBox` (`page.js:56`, `152`) call `checkVisibility` without `opacityProperty`. Pass `opacityProperty: true`. Test: `knowledge-base` `hidden::a_toast_that_has_faded_out_isnt_seen`.

**25. Text that an ancestor clips away counts as visible.** `<div style="height: 0; overflow: hidden"><p>Pass --region eu</p></div>` passes `assert_see`, and so does a slide outside the box of its carousel. `hasBox` at `page.js:150` looks at the element's own box. Intersect it with the boxes of the ancestors whose overflow is `hidden` or `clip`. Test: `knowledge-base` `hidden::text_that_an_ancestor_clips_away_isnt_seen`.

**26. `assert_see_nothing_in` counts hidden text and a script's source, and `assert_see_anything_in` passes on them.** `assert_see_nothing_in("#warnings")` fails for `<div id="warnings"><p hidden>The upgrade failed</p></div>`. Both read `textContent` (`page.js:509`, `511`). Read the text that `assert_see_in` reads. Test: `knowledge-base` `scope::an_element_that_shows_nothing_holds_nothing_to_see`.

**27. A horizontal or vertical SVG line counts as hidden.** `<line id="aisle" x1="10" y1="20" x2="190" y2="20" stroke="black" stroke-width="8"/>` fails `assert_visible`, and `click("#aisle")` fails with "isn't visible and enabled". The box of a shape leaves out its stroke, and `hasBox` at `page.js:150` wants a width and a height. For an SVG shape, accept a width or a height. Test: `seat-map` `shapes::a_horizontal_line_is_visible_and_takes_a_click`.

#### The page's source

**28. The source leaves out the comments before and after the `<html>` element.** `assert_source_has("<!-- built from")` fails for a comment between the doctype and `<html>`. `content` at `page.js:473` writes the doctype and `documentElement.outerHTML`. Write every child of the document. Test: `knowledge-base` `source::the_source_keeps_the_comments_around_the_html_element`.

**29. A step leaves its mark on its element.** After `press("Copy")`, the button has `data-laravel-browser="1"`: the page's scripts see it, `page.attribute` returns it, and `assert_not_present("[data-laravel-browser]")` fails. `mark` at `page.js:351` removes it only when the next step marks another element. Remove it when the step ends, or keep the element in `state` as `hold` does. Test: `knowledge-base` `source::a_step_leaves_no_mark_on_its_element`.

#### The mouse

**30. A click inside a scaled iframe lands as if the frame weren't scaled.** In `<iframe style="transform: scale(.5); transform-origin: 0 0">`, `within_frame("#f", |frame| frame.press("Go"))` clicks another button, or fails with "a click would miss the element". A frame with `zoom: .5` does the same. `outside` at `page.js:272` adds the frame's position and ignores its scale. Scale the point by `box.width / element.offsetWidth` first, or take it from `DOM.getContentQuads`. Tests: `seat-map` `transforms::a_seat_of_a_chart_in_a_frame_at_half_size_takes_a_click` and `transforms::a_seat_of_a_chart_in_a_frame_with_css_zoom_takes_a_click`.

**31. `drag` lets go before the browser sends `dragover` to the element under the drop.** A `draggable` element dragged onto a target 400 pixels below, which cancels only `dragover`, is never dropped: the page gets `dragenter` and `dragend`. Chrome sends only `dragenter` for the first move over an element, and `drag` at `driver.rs:388` releases right after its tenth move. Send one more `mouseMoved` at the end point before `mouseReleased`. Test: `seat-map` `drags::an_offer_dropped_on_a_basket_with_two_seats_carries_its_seat`.

**32. `click_at` doesn't scroll a spot out from under a fixed bar.** With a fixed bar of 60 pixels at the top and a box under it, `click_at("#box", 10, 10)` fails with "a click would miss the element", where `click("#box")` scrolls. `click_at` at `driver.rs:331` scrolls with `DOM.scrollIntoViewIfNeeded`, which leaves a spot in the window where it is. When the spot isn't reached, scroll it to the middle of the window. Test: `seat-map` `pointer::a_position_under_the_toolbar_is_scrolled_out_from_under_it`.

**33. A click passes and lands beside its element when moving the pointer changes the layout.** After `hover` on a hint whose `:hover::after` adds text before a button, `click` on the button passes, lands on the paragraph, and the button does nothing: the hint closes as the pointer leaves, and the button moves back. `click_point` at `driver.rs:337` moves, presses, and releases at the point it aimed at before the move. Move, aim again, and press once the point holds. Test: `knowledge-base` `flows::a_click_follows_a_button_that_moves_when_the_pointer_leaves_a_hint`.

#### Big pages

**34. A click on an element that the page re-renders fails once the page is big.** Beside a table of 20,000 rows, a button that a script replaces every 50 milliseconds can't be clicked: the step fails after 5 seconds with "no element matches `[data-laravel-browser="19"]`". Beside 1,000 rows it takes 0.2 seconds. `locate` marks the element and `aim` finds the mark in a second call (`page.rs:346`, `driver.rs:356`), and each call walks the whole document for shadow roots (`all`, `page.js:107`), so the two are over 100 milliseconds apart. Keep the marked element in `state`, or locate and aim in one call, and note shadow roots as they're attached in `start.js`. Tests: `log-viewer` `shapes::a_button_replaced_every_50_ms_is_clicked_beside_20_000_rows` and `shapes::a_button_redrawn_50_times_a_second_is_pressed_beside_20_000_rows`.

**35. A lookup by text overflows the stack beside a hidden tree 12,000 levels deep.** `assert_button_enabled("Expand spans")` fails with "RangeError: Maximum call stack size exceeded". `textOf` at `page.js:62` calls itself for each level, and a lookup by text walks hidden trees too. The cost also grows with the square of the depth: 0.4 seconds at 1,500 levels, 1.5 at 3,000, and 4.5 at 6,000. Walk the tree with a stack of its own, from the top, and descend only into children whose text holds the needle. Test: `log-viewer` `shapes::a_button_is_found_by_its_text_beside_collapsed_spans_12_000_deep`.

#### The network and the console

**36. The driver doesn't hear workers.** `wait_for_network_idle` returns while a dedicated worker's `fetch` is on its way, and `assert_no_console_logs` and `assert_no_javascript_errors` pass when a worker logs or throws. `chrome.rs:167` attaches to pages only, and `visit.rs:206` skips a request without a loader, which a worker's script is. Attach to each tab's workers without pausing them, and count their requests, messages, and errors with the tab's. Tests: `media-feed` `idle::a_download_in_a_worker_is_waited_for` and `smoke::an_error_in_a_worker_is_a_javascript_error`.

**37. `assert_no_console_logs` and `assert_no_smoke` miss what the browser itself writes to the console.** A page with `<script src="/missing.js">` passes `assert_no_smoke`. So does a `fetch` that answers 404, a request that CORS blocks, a script that `nosniff` refuses, and a blocked mixed-content script. A failed step's report leaves these messages out too. The driver records `Runtime.consoleAPICalled` only (`visit.rs:201`) and never enables the `Log` domain (`chrome.rs:358`). Send `Log.enable`, and record each `Log.entryAdded`. Tests: `media-feed` `smoke::a_script_that_fails_to_load_is_smoke` and `single-sign-on` `embeds::a_blocked_answer_is_in_the_console`.

**38. `within_frame` never loads a lazy iframe that is out of view.** `<iframe loading="lazy">` under 6,000 pixels of content: `within_frame` fails after 5 seconds with "the frame is still loading", and the page never scrolls. The `frame` operation at `page.js:403` waits without making the frame load. Set `loading` to `eager` and back, as `noBrokenImages` does at `page.js:587`: done from a test's script, that made `within_frame` pass. Test: `media-feed` `scrolling::a_lazy_frame_below_the_fold_opens`.

#### Hosts and HTTPS

**39. `acting_as` is lost when the visit's first response can't keep its session cookie.** With `APP_URL=https://shop.test`, `app.visit("http://shop.test/checkout").acting_as(&user)` follows the redirect to HTTPS as a guest. `Served::answer` at `server.rs:185` forgets the login once a response sets the session cookie, but the cookie is `Secure`, and the browser drops it from an HTTP response. Keep the login until a request brings the session cookie back. Test: `https-storefront` `schemes::acting_as_survives_the_redirect_from_http_to_https`.

**40. The browser ignores `Strict-Transport-Security` from the test's certificate.** After an HTTPS response with the header, `navigate("http://shop.test/...")` still opens over HTTP. Chrome obeys the header only without certificate errors, and `--ignore-certificate-errors` (`chrome.rs:27`) doesn't trust the certificate. Start Chrome with `--ignore-certificate-errors-spki-list=OnSxjPKXfZ+Pq7YggcZjbvMU2SsfsOTr5KlUC4NvGXc=`, the key of `certificate.der`: with that in `BROWSER_ARGS`, the test and the rest of the suite pass. Test: `https-storefront` `schemes::a_later_http_visit_is_upgraded_once_the_checkout_sent_hsts`.

**41. A URL whose host ends with a dot goes to the real network.** `app.visit("https://shop.test./")` fails with `net::ERR_SOCKS_CONNECTION_FAILED`, while `.host("shop.test.")` opens it. `Site::answers` at `site.rs:37` compares the host with its dot. Strip one dot from the end first. Test: `https-storefront` `hosts::a_url_whose_host_ends_with_a_dot_reaches_the_shop`.

**42. A URL without a scheme loses the default port it names.** With `APP_URL=https://shop.test:8443`, `visit("shop.test:443/x")` opens port 8443. `Site::with_scheme` at `site.rs:63` adds `APP_URL`'s port when the parsed URL has none, and the parser drops a scheme's default port. Add the port only when the text names none. Test: `https-storefront` `other_addresses::a_url_without_a_scheme_keeps_the_port_443_it_names`.

Bugs 7, 17, 24, 25, 32, and 37 could also be read as intended. If the framework keeps one as it is, remove the `#[ignore]`, turn the test around, and list the behaviour in the app's README.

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
