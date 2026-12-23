# Reverb chat

A chat over real WebSockets: announcements that anyone reads, a mention that only one person gets, and rooms that show who's in them and who's typing. The browser runs Laravel Echo, and each test starts the application's own `reverb:start` on a free port.

## What it stresses

- `reverb:start` and Laravel Echo end to end, with public, private, and presence channels, and refusals from each channel's callback
- several people in one test, each with a socket of their own, and assertions that wait for what the server pushes
- whispers, and `to_others` with two tabs of one person
- a person who leaves with their last tab, and `back` to a room whose socket closed
- a server that stops and starts again, a page that opens while it's down, and the messages it missed
- `REVERB_APP_ALLOWED_ORIGINS`, which reads the host that the page keeps from `APP_URL`

## Running

Build the frontend before the tests:

```shell
npm ci && npm run build
cargo test --test browser
```

The suite has 15 tests.

`Reverb` in `tests/browser/support.rs` runs the server. Its port is configuration, so each test creates its application with `#[laravel::test(app = app)]`, which starts the server first. The ports begin at 21000, below the ones that the system gives to outgoing connections, so a stopped server finds its port free when it starts again.
