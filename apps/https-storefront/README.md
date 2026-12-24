# HTTPS storefront

Clay & Kiln, a pottery shop served at `https://shop.test`: a catalogue of forty pieces, a cart kept in the session, a checkout that sends plain HTTP to HTTPS, receipts with a SHA-256 checksum, signed tracking links, and an account area on `account.shop.test`. Another company's site, `trusted-reviews.example`, links to the shop, frames its rating widget, and posts reviews to it.

## What it stresses

- an `https` `APP_URL`: `assert_scheme_is`, `assert_port_is`, `assert_host_is`, and `assert_url_is` with full URLs and wildcards, `page.url()`, and what the application saw of each request (scheme, host, port, address, connection)
- the same application over plain HTTP on port 80, on either port with either scheme, and on `https://shop.test:8443`, where ports 8443, 443, and 80 all answer
- secure contexts on a host that isn't `localhost`: `crypto.subtle` checksums checked against the test's own, the clipboard, and a service worker on each host, and their absence over HTTP
- cookies with `Secure`, `HttpOnly`, `SameSite`, `Path`, `Domain`, `Max-Age`, and the `__Host-` and `__Secure-` prefixes, read in the page and on the server; which of them cross to HTTP, to the account's host, and to another site's link, frame, and form
- `visit(...).cookie(...)` over HTTPS, with odd values, with prefixed names, on a chosen host, and with `SESSION_DOMAIN`
- `host(...)`, URLs without a scheme, deeper subdomains, capitals, a dot after the host, an internationalised name, an IPv4 address with a port, and `http://[::1]:8000`
- `acting_as` on the host a visit opens on, on the other host with and without `SESSION_DOMAIN`, across redirects, and two shoppers at once
- `http://shop.dev`, which Chrome only opens over HTTPS: the application's links and redirects follow the request, and a link signed for `APP_URL` no longer fits
- mixed content: Chrome upgrades the `http://` image and blocks the `http://` script, which no console assertion notices
- the connection under load: forty images, forty fetches at once, a 5 MB upload, a streamed feed, a 2 MB form, and thirty page views on kept-alive connections
- a server that isn't the shop's, on a name under `localhost`, which the test passes through to the real one

## Running

```shell
cargo test --test browser
```

The suite has 55 tests, 5 of them ignored.

## Framework bugs

Found at [`450efaf`](https://github.com/nunomaduro/rust-framework/commit/450efafcdb082517d72923e62557a4781a0b9c04). Each ignored test fails until the framework has a fix.

| Test | Bug |
| --- | --- |
| `schemes::acting_as_survives_the_redirect_from_http_to_https` | `acting_as` is lost when the visit's first response can't keep its session cookie |
| `schemes::a_later_http_visit_is_upgraded_once_the_checkout_sent_hsts` | The browser ignores `Strict-Transport-Security` from the test's certificate |
| `hosts::a_url_whose_host_ends_with_a_dot_reaches_the_shop` | A URL whose host ends with a dot goes to the real network |
| `other_addresses::a_url_without_a_scheme_keeps_the_port_443_it_names` | A URL without a scheme loses the default port it names |
| `load::a_list_of_four_thousand_lines_fills_a_text_area` | `fill` takes seconds for a text area's value of a few thousand lines |

**`acting_as` across a redirect to HTTPS.** With `APP_URL=https://shop.test`, `app.visit("http://shop.test/checkout").acting_as(&user)` lands on the HTTPS page as a guest. The redirect over HTTP starts the session, so `Served::answer` in `src/testing/browser/server.rs:185-192` sees the session's `Set-Cookie` and forgets the login. The cookie is `Secure`, and the browser drops a secure cookie from an HTTP response, so the next request starts a second session without the login. A redirect from a global middleware, before the session starts, keeps the login. Fix: keep the login until a request comes back with the session's cookie, instead of until a response sets it.

**HSTS.** The checkout answers with `Strict-Transport-Security: max-age=31536000`, and a later `navigate("http://shop.test/...")` still opens over HTTP. Chrome obeys the header only on a connection without certificate errors, and `--ignore-certificate-errors` (`src/testing/browser/chrome.rs:27`) lets the test's certificate through without trusting it. With `BROWSER_ARGS="--ignore-certificate-errors-spki-list=OnSxjPKXfZ+Pq7YggcZjbvMU2SsfsOTr5KlUC4NvGXc= --user-data-dir=<dir>"`, which trusts the key of `certificate.der`, the test passes and so does the rest of the suite. Fix: start Chrome with that flag for the built-in certificate.

**A dot after the host.** `app.visit("https://shop.test./")` fails with `net::ERR_SOCKS_CONNECTION_FAILED`, while `.host("shop.test.")` opens the same address. `Site::answers` in `src/testing/browser/site.rs:37-43` compares the host as Chrome sends it, with its dot, to `APP_URL`'s. Fix: strip one dot from the end of the host before comparing.

**The default port.** With `APP_URL=https://shop.test:8443`, `app.visit("shop.test:443/x")` opens `https://shop.test:8443/x`, and with `http://localhost:8000`, `visit("localhost:80/x")` opens port 8000. `Site::with_scheme` in `src/testing/browser/site.rs:63-65` adds `APP_URL`'s port when the parsed URL has none, and the parser drops a port that is its scheme's default. Fix: add the port only when the text names none.

**`fill` and line breaks.** In `<textarea name="lines">`, `fill("lines", value)` takes 0.4 s for 500 lines, 1.5 s for 1,000, 6 s for 2,000, and 14 s for 3,000. At 4,000 it fails with "Chrome didn't answer `Input.insertText` within 15s", and the failure prints the whole value. One line of 320 KB takes 0.08 s. `setValue` in `src/testing/browser/page.js:434-440` clears the field and leaves the text to `Input.insertText` (`page.rs:438-442`, `driver.rs:398`), which Chrome handles one line break at a time. `setRangeText` with an `input` event writes 20,000 lines in 0.02 s. The suite writes its 150,000 lines from a script. Fix: set a value that has line breaks with the field's own setter and an `input` event, as `setValue` does for the types that can't be typed.
