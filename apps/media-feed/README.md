# Media feed

Lumen, a photo feed: posts whose photos load lazily, infinite scroll with a "Load more" button, a lightbox, likes that show before the server has them, a banner for new photos that a poller finds, comments that stream in with `fetch` and a `ReadableStream`, and analytics beacons. Posts live in memory, and routes draw the photos, so a test can make one slow, missing, or of the wrong type.

## What it stresses

- `wait_for_network_idle` after each kind of request: `fetch`, `XMLHttpRequest`, `sendBeacon`, a chain, a streamed body, a redirect, a preflight, the browser's cache, `data:` and `blob:` URLs, a worker, an event stream, a long poll, and a poller
- the same wait after a `500`, a stream that the server cuts, an `AbortController`, and a reader that cancels
- the wait right after `visit`, `navigate`, `refresh`, and `back`, in a tab that a click opened, and inside `within_frame`
- a check on the page or the server right after each wait returns, so a wait that returns early fails
- `assert_no_broken_images` with lazy photos below the fold and in a closed drawer, `<picture>` and `srcset`, a slow photo, a `404`, an empty `src`, a wrong content type, an `onerror` placeholder in a shadow root, and a slideshow
- what `assert_no_broken_images` never looks at: frames, CSS backgrounds, and an `<img>` that a script fills later
- `assert_no_smoke` on a clean feed, and the failure messages of the console assertions for every console method, kind of value, and place an error is thrown
- clicks on targets far down the page, under a sticky header, in a nested scrolling list, in rows that snap, and in a list that grows above the target
- a lazy iframe that `within_frame` has to wait for
- `wait(duration)` for a debounced beacon that the page never shows

## Running

```shell
cargo test --test browser
```

The suite has 57 tests, 4 of them ignored.

## Framework bugs

These tests reproduce open framework bugs at the pinned commit, and are ignored until a fix is pinned. Run them with `cargo test --test browser -- --ignored`.

| Test | Bug |
| --- | --- |
| `idle::a_download_in_a_worker_is_waited_for` | `wait_for_network_idle` returns while a dedicated worker's request is on its way. The driver attaches only to pages (`chrome.rs:167`), so it never hears a worker's requests, and it skips the request for the worker's own script (`visit.rs:206`). |
| `smoke::an_error_in_a_worker_is_a_javascript_error` | `assert_no_javascript_errors` and `assert_no_console_logs` pass when a worker throws or logs, for the same reason: no session is attached to the worker. |
| `smoke::a_script_that_fails_to_load_is_smoke` | `assert_no_console_logs` and `assert_no_smoke` pass when the browser's console shows its own error, such as "Failed to load resource" for a `404` script or a request that CORS blocked. The driver reads `Runtime.consoleAPICalled` only (`visit.rs:201`) and never enables the `Log` domain (`chrome.rs:358`). |
| `scrolling::a_lazy_frame_below_the_fold_opens` | `within_frame` on an `<iframe loading="lazy">` that is out of view fails after 5 seconds with "the frame is still loading". The `frame` operation waits for the frame without making it load (`page.js:403`), where `noBrokenImages` makes a lazy image load (`page.js:587`). |

## Behaviour worth knowing

These tests pin behaviour that is arguably intended, but that surprised us.

| Test | Behaviour |
| --- | --- |
| `idle::the_wait_ends_before_a_retry_that_a_timer_sends_later` | The wait ends after 500 milliseconds of quiet, so it doesn't cover a request that a timer sends later than that. |
| `idle::a_feed_that_polls_five_times_a_second_is_never_idle` | The failure says "keeps sending requests" or names the poll as one that "hasn't finished", depending on the moment the 5 seconds end. |
| `streams::a_beacon_sent_while_leaving_doesnt_keep_the_next_page_busy` | The requests of the page that left are forgotten, so the wait doesn't cover a beacon sent on `pagehide`. |
| `images::a_story_that_a_script_would_load_on_scroll_isnt_looked_at` | An `<img>` without a `src` isn't an image yet, so a lazy loader's broken photos pass. |
| `images::a_photo_that_the_browser_can_draw_isnt_broken_whatever_its_status_or_type` | A `404` with an image as its body passes, and so does a PNG sent as `text/plain`. An SVG sent as `text/plain` is broken. |
| `smoke::console_values_are_shown_as_the_browser_previews_them` | `%d` and `%s` stay in the message, a nested object shows as `Array(2)` or `Object`, and a long text inside an object is cut in the middle. |
| `smoke::every_console_method_counts_as_a_message` | `console.groupEnd()` counts as a message, and `console.assert(false)` shows as `console.assert`. |
