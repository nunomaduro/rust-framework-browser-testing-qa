# Offline PWA

Field notes that work without the server: a service worker caches the notes and answers every other page with an offline page, notes wait in IndexedDB until the server has them, and a new version of the app installs once the user accepts it.

## What it stresses

- a service worker that registers, claims its page, and answers navigations, reloads, `back`, and `forward`
- a worker, a cache, and an IndexedDB database that belong to one visit, and a second tab that shares them
- scripts that wait for IndexedDB, `caches`, and `navigator.serviceWorker`
- a page that reloads itself when a new worker takes over

Most tests take the browser offline with `offline()` and `online()`. In some, the server is down as well, or instead: a gateway answers `503` in place of the server, which the worker treats the same way.

## Running

```shell
cargo test --test browser
```

The suite has 15 tests, one of them ignored.

## Open framework bug

`notes::a_page_that_reloads_offline_sends_nothing` is ignored, and fails at [`369cdcd`](https://github.com/nunomaduro/rust-framework/commit/369cdcdaf5d9d836fa4c815dae28429bd5dfb0f5). See [bug 4](../../README.md#open-bugs): a page that a reload replaces while offline can still reach the application. `notes::notes_wait_for_the_network_and_survive_a_reload` takes the server down during its reload for the same reason.

## Framework regressions

Every test here needs the fix for [15. Service workers and shared workers never started](../../README.md#framework-bugs).
