# Navigation and history

A documentation site for moving around: links, fragments, query strings, redirects of every kind, post-redirect-get, and pages that change the URL from JavaScript with `pushState`, the hash, and `location.replace`.

## What it stresses

- every URL assertion: URL, scheme, host, port, path, query string, fragment, and `assert_route`
- permanent redirects, redirect chains, and an open-redirect guard
- `back`, `forward`, and `refresh` across pages, fragments, `pushState`, and `hashchange`
- navigating to `APP_URL`, which reaches the test server

## Running

`APP_URL` is the made-up `http://navigation.test`.

```shell
cargo test --test browser
```

The suite has 139 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `history::back_from_another_origin` | [6. `back` and `forward` do nothing next to an entry on another origin](../../README.md#framework-bugs) |
