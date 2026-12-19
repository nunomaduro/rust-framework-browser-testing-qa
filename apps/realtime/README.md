# Realtime

A team chat whose pages update live over server-sent events: messages, mentions that notify, an unread badge and toast, notifications marked read on one page and cleared on the others, typing indicators, and who's online. The test acts as the server through the shared `Hub`, and some tests open two people's browsers at once.

## What it stresses

- `EventStream::channel` held open while steps run, and assertions that wait for content the server pushes after the page loads
- the test pushing events with `app.swap(Hub::default())`, then reading what the browser did to the hub
- two browsers in one test: a second `app::testing::create()` with `swap_as` on the same hub, each with its own session
- presence that ends when a page stops listening, which shows that a navigation closes the stream
- events for one person filtered out of everyone else's stream
- notifications marked read on one device clearing the badge on another
- `PreventRequestForgery` accepting same-origin `fetch` without a CSRF token, and validation running before the handler's 401

## Running

```shell
cargo test --test browser
```

The suite has 122 tests.

A test with a second browser holds two of the framework's browser slots. `pair` in `tests/browser/support.rs` runs those tests one at a time, so that two of them can never each hold one slot while they wait for another.
