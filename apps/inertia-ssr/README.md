# Inertia SSR

Recipes in Inertia and React, rendered first by a Node server: a page that hydrates late, one that renders differently in the browser, one that only the browser can render, and an account whose history is encrypted.

## What it stresses

- clicks, typing, and links right after a load, while the server's page is visible and its script isn't running yet
- a hydration mismatch, which React repairs and reports as a JavaScript error
- the fallback to the browser when the SSR server is down, goes down between two pages, or fails to render one
- the title and the meta tags that both sides render
- `back` and `forward` through encrypted history, which Inertia restores asynchronously, and `back` after a logout has thrown its key away

## Running

The build makes the browser's bundle and the server's. The tests need Node.

```shell
npm ci && npm run build
cargo test --test browser
```

The suite has 12 tests.

`Ssr` in `tests/browser/support.rs` runs the server on a port of the test's own. The framework has no setting for the server's address, so `HandleInertiaRequests::configure` sets it with `HttpGateway` from the `inertia-laravel-rust` crate, which the framework uses.
