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

The suite has 116 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `panels::a_closed_details_hides_its_content` | [3. text inside a closed `<details>` counted as visible](../../README.md#framework-bugs) |
| `panels::a_click_survives_a_re_render_of_its_element` | [7. a click failed when its element was re-rendered after it was found](../../README.md#framework-bugs) |
