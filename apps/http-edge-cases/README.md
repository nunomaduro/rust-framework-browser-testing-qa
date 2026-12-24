# HTTP edge cases

Beacon's developer portal: a status page with "ping" and "acknowledge" actions that answer `204 No Content`, short links that redirect in every way HTTP allows, an API explorer that returns JSON, text, XML, CSV, and images, a changelog with a feed, legal documents in three encodings, a release podcast, a contact page, a rate-limited endpoint, a request inspector, and a maintenance mode. Its state lives in memory, with a record of every request that the tests read back.

## What it stresses

- navigations that commit no page: `204` and `205` from a link, a form, and `fetch`, `mailto:`, `tel:`, and unknown schemes, downloads, a `javascript:` link, `window.stop()`, a link to the page itself or to a fragment, a form with `target="_blank"`, and a server that hangs up, each with the time of the click and of the next two clicks
- redirects: 301, 302, 303, 307, and 308 after a GET and after a POST, a chain of 10, a loop, a fragment, a query, another host, `mailto:`, a `Refresh` header, `<meta http-equiv="refresh">`, `location.assign` and `location.replace` after timers and a `fetch`, and what `back()` does after each
- the application's own error pages for 403, 404, 419, 429, 500, and 503, a 500 without debug details, and the report of a failed step
- documents that aren't HTML pages: JSON, text, XML, RSS, SVG, PNG, XHTML, an empty body, HTML without its outer tags, 3 MB of JSON, ISO-8859-1, Shift_JIS, a byte-order mark, and `nosniff`
- a first byte after 3 seconds, a body streamed over 2 seconds, and a response that never ends
- `ETag` and `304`, `max-age`, `no-store`, `Expires`, and cookie lifetimes, with the application's clock moved away from the browser's
- an `<audio>` element that reads a WAV file through range requests
- the headers, address, and HTTP version that reach the application, `PUT`, `PATCH`, and `DELETE` from `fetch` and from spoofed forms, 5 MB bodies, and the six connections that HTTP/1.1 gives a host, with event streams open

## Running

```shell
cargo test --test browser
```

The suite has 93 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `uncommitted::a_link_answered_with_204_loads_nothing`, `a_link_answered_with_205_loads_nothing`, `a_form_answered_with_204_stays_on_its_page`, `a_form_answered_with_205_keeps_what_was_typed`, `a_mailto_link_leaves_the_page_as_it_is`, `a_tel_link_leaves_the_page_as_it_is`, `a_link_with_an_unknown_scheme_leaves_the_page_as_it_is`, `redirects::a_redirect_to_a_mailto_address_leaves_the_page_as_it_is`, `contact::a_visitor_tries_the_links_writes_a_message_and_acknowledges` | After a click started a navigation that opened no page, that click and every later click on the page waited 5 seconds |

## Behavior that the tests pin

These aren't bugs, but they surprise:

- `visit` to an address that answers `204`, that downloads (which includes a CSV shown inline), or that redirects forever fails with Chrome's reason, such as `net::ERR_ABORTED`.
- Chrome's own error page is at `chrome-error://chromewebdata/` with no title and no visible text, so URL assertions after a failed navigation don't see the address that failed.
- A click on a link waits for the whole of a streamed page. A step on a page that a script opened runs as soon as its element arrives, which can be before the scripts at the end of the page.
- A click to a page that never finishes takes 5 seconds, and a `visit` or `navigate` to one fails after 15.
- The test's proxy speaks HTTP/1.1 only, also over TLS, so a host gets six connections. Six open event streams leave none: the next request waits, and a navigation fails after 15 seconds.
- `travel` moves the application's clock only. The browser dates cookies and cached pages by the real time, so `Expires` from an application in the past has already passed, and `Max-Age` never runs out.
- `back()` rebuilds a page from the cache without a request, even without cache headers. The browser restores the values of its fields without an `input` event, and the page's scripts start over.
- The browser keeps 301 and 308 redirects, so the second click on such a link sends no request.
- The test browser sends `Accept-Language: en-US`, and sends `Sec-Fetch-Site` over plain HTTP only to `localhost`.
- `assert_no_console_logs` and `assert_no_smoke` fail on what Chrome itself writes to the console, such as a script that `X-Content-Type-Options: nosniff` refuses.
