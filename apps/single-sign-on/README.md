# Single sign-on

Workbench, a project tool that keeps nothing of its own about who a person is. Acme ID signs people in with an OAuth authorization-code flow, Acme Pay takes the payment on its hosted checkout page, and Acme Help serves the help widget and the status API. Each test starts the three of them as real HTTP servers on free ports of `127.0.0.1` (`tests/browser/support.rs`), and swaps in the `Partners` service that tells the application where they are. The browser reaches them through the test's proxy, and the application reaches Acme ID server to server with the HTTP client.

## What it stresses

- leaving the application for another origin and coming back, by a link, a redirect, a posted form, and a popup, with every URL assertion on both sides
- steps on another origin's pages: `fill`, `type_in`, `keys`, `press`, `select`, `check`, `uncheck`, a `confirm` dialog, and `refresh`
- `back` and `forward` across origins several times in a row, at both ends of the history, and to and from the browser's error page
- an authorization-code flow with `state` in the session and PKCE, whose code the application trades with a real request to `127.0.0.1`, and once with `client::fake()`
- a forged `state`, a replayed code, consent denied, and an Acme ID that takes two seconds, answers 500, or is down for the browser, for the application, or until a refresh
- addresses that the proxy resolves: another port of `localhost`, a name under `.localhost`, and an application at `https://workbench.test` with Acme ID over `http`
- `SameSite=Lax` when another site posts back (`response_mode=form_post`): the session is missing, the forgery check fails, a relay through a `GET` finds it, and a post from another port of `localhost` brings it
- Acme ID's own session next to the application's: a second sign-in without a form, two visits as two people, and signing out through Acme ID's redirect
- a popup that posts a message to its opener and closes itself, with and without a step inside it
- a frame of another origin that sizes itself with `postMessage`, and `within_frame`'s message for it
- `fetch` to another origin: shared, blocked with and without a handler, preflighted, with credentials, megabytes, and `wait_for_network_idle` over three slow answers
- a hosted checkout that returns on a signed URL, with the webhook delivered by the HTTP test client while the browser's page polls
- thirty pictures from Acme ID at once, a two-megabyte page from it, and the same page while it's down

## Running

```shell
cargo test --test browser
```

The suite has 64 tests, 2 of them ignored.

## Framework bugs

These tests are ignored until the framework fixes the bug. Each fails with `cargo test --test browser -- --ignored`.

| Test | Bug |
| --- | --- |
| `history::forward_on_the_newest_page_returns_at_once_after_acme_id` | `forward` with nowhere to go waits 5 seconds, and then passes, once the tab's history holds a page of another origin. Within the application it returns at once (`history::forward_on_the_newest_page_returns_at_once_within_the_application`). |
| `embeds::a_blocked_answer_is_in_the_console` | `assert_no_console_logs` passes over what the browser itself writes to the console, such as a request blocked by CORS or a resource that answers 404. A failed step's report leaves those messages out too. |

## Behaviour the tests pin

These are surprising, but arguably intended.

| Test | Behaviour |
| --- | --- |
| `failures::a_click_to_a_server_that_is_down_lands_on_the_browsers_empty_error_page` | A click that leads to a server that is down passes. The page is `chrome-error://chromewebdata/`, which is empty, and nothing says which address failed or why. |
| `failures::a_visit_to_a_server_that_is_down_fails_with_the_proxys_error` | A visit there fails with `net::ERR_SOCKS_CONNECTION_FAILED`, the proxy's error, and not `net::ERR_CONNECTION_REFUSED`. |
| `history::refreshing_the_answer_to_a_posted_form_posts_it_again_without_asking` | `refresh` on the answer to a posted form posts the form again. A person's browser asks first. |
| `history::an_ip_address_without_a_scheme_is_a_path_of_the_application`, `history::another_port_of_localhost_without_a_scheme_fails_to_open` | Without a scheme, `127.0.0.1:<port>/login` opens the application's 404 page for that path, and `localhost:<port>/login` fails with `net::ERR_ABORTED`. |
| `sign_in::assert_route_passes_on_acme_ids_page_with_the_same_path` | `assert_route` and `assert_path_is` compare the path alone, so they pass on another origin's page with the same path. |
| `sign_in::a_server_on_another_port_of_localhost_gets_the_applications_cookies` | Cookies ignore the port, so any server on another port of `localhost` gets the session cookie of an application at the default `APP_URL`. |
| `cross_site::a_post_from_another_site_signs_the_member_out` | A post from another site comes without the session cookie, and the session that the application starts for it replaces the member's. |
| `cross_site::a_post_from_a_name_under_localhost_arrives_without_the_session` | `id.localhost` and `localhost` are different sites to the browser, though one is under the other. |
