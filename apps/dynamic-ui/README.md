# JavaScript-heavy UI

Widgets that live in the browser: tabs, a modal, an accordion, menus on hover and right click, drag and drop, keyboard shortcuts, a layout that responds to the viewport, and a todo list kept in `localStorage`.

## What it stresses

- `hover`, `right_click`, `drag`, `keys`, and `resize`
- visibility assertions on content that scripts show and hide
- focus, ARIA attributes, and keyboard navigation
- `localStorage` within a test and its absence in the next

## Running

```shell
cargo test --test browser
```

The suite has 115 tests and 1 ignored one.

## Framework bugs

The ignored test reproduces a framework bug that isn't fixed yet. Run it with `cargo test --test browser -- --ignored`; it fails until the bug is fixed.

| Test | Bug |
| --- | --- |
| `panels::a_click_survives_a_re_render_of_its_element` | [7. a click fails when its element is re-rendered after it's found](../../README.md#framework-bugs) |

## Framework regressions

This test reproduced a framework bug that is now fixed, and stays as a regression test.

| Test | Bug |
| --- | --- |
| `panels::a_closed_details_hides_its_content` | [3. text inside a closed `<details>` counts as visible](../../README.md#framework-bugs) |
