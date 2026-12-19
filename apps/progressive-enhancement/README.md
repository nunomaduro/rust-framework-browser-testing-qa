# Progressive enhancement

A cookbook whose forms work as plain HTML and get better with JavaScript. Search updates the results as you type, and "Load more" appends the next page. Likes and bookmarks show at once and roll back when the server refuses them. Comments are added from the server's own markup and deleted at once, then put back where they were if the delete fails. Without JavaScript, the same forms post, redirect back, and flash a message, with errors and old input.

Most tests run twice, once with the page's script and once without it. The browser can't turn JavaScript off, so a `js=off` cookie makes the server send its pages without their scripts. That is what a browser without JavaScript would run, though a real one would also show `<noscript>` content, which this can't test.

## What it stresses

- the same assertions passing both ways, with a marker on `window` that tells an update in place from a full page load
- optimistic UI: a pending state seen before a slow server answers, then the rollback when it refuses, using switches on the app's `Kitchen` that the test flips
- `fetch` partials: an `X-Fragment` request for the results and a comment rendered by the same template as the page, checked against the markup after a reload
- a search that ignores stale responses, and `history.replaceState` read back with `assert_query_string_has`
- `Redirect::back().with_input(...)` so a failed post keeps what was typed without a script too, and Post/Redirect/Get so a reload posts nothing
- `PreventRequestForgery`, `TrimStrings` on query strings, and `ValidRequest` answering JSON or a redirect from one handler

## Running

```shell
cargo test --test browser
```

The suite has 114 tests.
