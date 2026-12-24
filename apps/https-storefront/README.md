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
- mixed content: Chrome upgrades the `http://` image and blocks the `http://` script, which the console assertions report
- the connection under load: forty images, forty fetches at once, a 5 MB upload, a streamed feed, a 2 MB form, and thirty page views on kept-alive connections
- a server that isn't the shop's, on a name under `localhost`, which the test passes through to the real one

## Running

```shell
cargo test --test browser
```

The suite has 56 tests, 1 of them ignored.

## Framework bugs

`hosts::a_url_whose_host_ends_with_a_dot_reaches_the_shop` is ignored, and fails at [`369cdcd`](https://github.com/nunomaduro/rust-framework/commit/369cdcdaf5d9d836fa4c815dae28429bd5dfb0f5). See [bug 1](../../README.md#open-bugs): a URL whose host ends with a dot goes to the real network, though `.host("shop.test.")` opens the same address.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `schemes::acting_as_survives_the_redirect_from_http_to_https` | `acting_as` was lost when the visit's first response couldn't keep its session cookie |
| `schemes::a_later_http_visit_is_upgraded_once_the_checkout_sent_hsts` | The browser ignored `Strict-Transport-Security` from the test's certificate |
| `other_addresses::a_url_without_a_scheme_keeps_the_port_443_it_names` | A URL without a scheme lost the default port it named |
| `load::a_list_of_four_thousand_lines_fills_a_text_area` | `fill` took seconds for a text area's value of a few thousand lines |
