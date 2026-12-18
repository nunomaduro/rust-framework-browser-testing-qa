# Inertia and React SPA

A task board with an Inertia and React frontend: client-side links, forms that show validation errors without a reload, flashed toasts, deferred and partially reloaded props, and error pages rendered by a React component.

## What it stresses

- client-side visits that keep one document, checked with a marker on `window`
- back, forward, and refresh across client-side and full page loads
- React-controlled inputs, debounced searches, and `useForm` errors
- deferred props, partial reloads, and the error component for 404s

## Running

The frontend is built with Vite. Run `npm ci && npm run build` once before the tests; `public/build` isn't committed.

```shell
cargo test --test browser
```

The suite has 101 tests and 2 ignored ones.

## Framework bugs

Each ignored test reproduces a framework bug. Run them with `cargo test --test browser -- --ignored`; they fail until the bug is fixed.

| Test | Bug |
| --- | --- |
| `forms::clear_empties_a_react_controlled_field` | [2. `clear` empties a React-controlled input without React seeing it](../../README.md#framework-bugs) |
| `tasks::clearing_the_search_shows_every_task` | [2. `clear` empties a React-controlled input without React seeing it](../../README.md#framework-bugs) |
