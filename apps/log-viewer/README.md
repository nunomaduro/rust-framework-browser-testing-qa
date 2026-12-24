# Log viewer

An operations log viewer: a table that shows 1,000, 5,000, or 20,000 entries at once, with a level filter, a search, a checkbox per row, a detail drawer, a live tail over server-sent events, and a CSV export. Beside it are a grid of service tiles built as web components, the fleet's hosts with their alert thresholds, a page per incident with its trace, spans, metrics, causes, raw dump, and attachments, and a diagnostics page that loads the browser and the server on purpose.

## What it stresses

- text and selector lookups on 20,000 rows and 222,000 elements: `assert_see`, `assert_dont_see`, `assert_see_in`, `assert_count`, `assert_visible`, `assert_missing`, `page.text`, `press` and `click` by a text that 20,000 others start like, and the first usable of 2,000 buttons with one label
- steps on a page that size: `fill`, `type_in_slowly`, `select` among 10,000 options, `check` by value among 20,000 boxes, a click 400,000 pixels down, `hover`, `drag`, and `keys`
- shapes that could break the page script: 2,000 shadow roots, spans nested 1,500 deep, a text node of 5 MB, an attribute of 1 MB, a table 300 columns wide, frames five deep, and a status that the live tail redraws 50 times a second
- large values between the browser and the test: 100,000 entries and a string of 5 MB from `script`, the content of a 20 MB page, a script of 1 MB, 20 files and a file of 10 MB through `attach`
- long tests: 1,000 steps in one chain, 300 awaits, 200 navigations, 20 tabs, 15 visits at once, and pages that close when the test drops them
- a busy page and a busy proxy: a main thread blocked for 3 seconds, 10,000 timers, 10,000 console messages before a failure, 1,000 requests at once, a response of 30 MB in pieces, and 50 slow requests held open at once
- a time budget for each of these steps, about four times what it took on a busy machine, and a check that 20 times the rows cost at most 80 times the time

## Running

```shell
cargo test --test browser
```

The suite has 65 tests, 1 of them ignored. With `-- --nocapture`, each timed step prints a `TIMING` line with what it took and its budget.

## Framework bugs

`shapes::a_button_is_found_by_its_text_beside_collapsed_spans_12_000_deep` is ignored, and fails at [`369cdcd`](https://github.com/nunomaduro/rust-framework/commit/369cdcdaf5d9d836fa4c815dae28429bd5dfb0f5). See [bug 2](../../README.md#open-bugs): a lookup by text overflows the stack beside a deep hidden tree. Chrome itself crashes the tab when a tree that it lays out is 3,000 levels deep, so only a hidden tree gets this far.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `shapes::a_button_redrawn_50_times_a_second_is_pressed_beside_20_000_rows`, `shapes::a_button_replaced_every_50_ms_is_clicked_beside_20_000_rows` | A click on an element that the page re-renders failed once the page was big |
