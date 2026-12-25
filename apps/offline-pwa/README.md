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

The suite has 15 tests.

## Framework regressions

Every test here needs the fix for [15. Service workers and shared workers never started](../../README.md#framework-bugs).
