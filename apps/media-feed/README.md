# Media feed

Lumen, a photo feed: posts whose photos load lazily, infinite scroll with a "Load more" button, a lightbox, likes that show before the server has them, a banner for new photos that a poller finds, comments that stream in with `fetch` and a `ReadableStream`, and analytics beacons. Posts live in memory, and routes draw the photos, so a test can make one slow, missing, or of the wrong type.

## What it stresses

- `wait_for_network_idle` after each kind of request: `fetch`, `XMLHttpRequest`, `sendBeacon`, a chain, a streamed body, a redirect, a preflight, the browser's cache, `data:` and `blob:` URLs, a worker, an event stream, a long poll, and a poller
- the same wait after a `500`, a stream that the server cuts, an `AbortController`, and a reader that cancels
- the wait right after `visit`, `navigate`, `refresh`, and `back`, in a tab that a click opened, and for a request of the page in a frame
- a check on the page or the server right after each wait returns, so a wait that returns early fails
- `assert_no_broken_images` with lazy photos below the fold and in a closed drawer, `<picture>` and `srcset`, a slow photo, a `404`, an empty `src`, a wrong content type, an `onerror` placeholder in a shadow root, and a slideshow
- what `assert_no_broken_images` never looks at: frames, CSS backgrounds, and an `<img>` that a script fills later
- `assert_no_smoke` on a clean feed, and the failure messages of the console assertions for every console method, kind of value, and place an error is thrown
- clicks on targets far down the page, under a sticky header, in a nested scrolling list, in rows that snap, and in a list that grows above the target
- a lazy iframe that loads once the test scrolls to it
- `wait(duration)` for a debounced beacon that the page never shows

## Running

```shell
cargo test --test browser
```

The suite has 56 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `idle::a_download_in_a_worker_is_waited_for` | `wait_for_network_idle` returned while a worker's request was on its way |
| `smoke::an_error_in_a_worker_is_a_javascript_error` | The console assertions missed a worker's errors and messages |
| `smoke::a_script_that_fails_to_load_is_smoke` | The console assertions missed the browser's own messages, such as a script that failed to load |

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
