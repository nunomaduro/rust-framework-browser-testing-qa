# Admin data table

A table of 37 orders for an admin: columns sorted by their headings, a search and status filter, page sizes, rows selected for bulk actions, names and statuses edited in place, columns hidden from a menu, and a CSV export of what the table shows.

## What it stresses

- sorting through heading links with `aria-sort`, ties kept in order, and `#[laravel::query]` falling back from values its rules refuse
- a "select all" checkbox that turns indeterminate, a selection total, and Shift with an arrow key extending the selection
- cells edited in place with `fetch`: Enter saves, Escape cancels, and a 422 keeps the field open with its error
- a form whose checkboxes sit in the table through the `form` attribute, and bulk actions that skip rows they can't change
- hidden columns kept in `localStorage`, and a CSV export that follows the sort, filters, columns, and selection, read with `fetch`
- a "Download this page" button that builds a CSV of the rows and columns the page shows, as a `Blob` the browser saves under the page's number, which the tests read from the link the button makes

## Running

```shell
cargo test --test browser
```

The suite has 111 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `export::clicking_download_is_as_quick_as_any_click` | [9. A click that started a download waited 5 seconds, and so did every later click](../../README.md#framework-bugs) |
| `export::a_click_after_exporting_everything_is_quick` | [9. A click that started a download waited 5 seconds, and so did every later click](../../README.md#framework-bugs) |
