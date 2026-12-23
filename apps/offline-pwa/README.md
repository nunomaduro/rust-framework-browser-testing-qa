# Offline PWA

Field notes that work without the server: a service worker caches the notes and answers every other page with an offline page, notes wait in IndexedDB until the server has them, and a new version of the app installs once the user accepts it.

## What it stresses

- a service worker that registers, claims its page, and answers navigations, reloads, `back`, and `forward`
- a worker, a cache, and an IndexedDB database that belong to one visit, and a second tab that shares them
- scripts that wait for IndexedDB, `caches`, and `navigator.serviceWorker`
- a page that reloads itself when a new worker takes over

The framework can't take the browser offline, so the test makes the server answer `503`, as a gateway does, and the worker treats that as offline. See item 15 in [`AGENTS.md`](../../AGENTS.md#missing-api-found-by-the-newer-apps).

## Running

```shell
cargo test --test browser
```

The suite has 13 tests.

## Framework regressions

Every test here needs the fix for [15. Service workers and shared workers never started](../../README.md#framework-bugs).
