# Kanban canvas

A board whose cards move with pointer events and scrolls when one is held at its edge, a backlog of a thousand cards that renders only the ones in view, and a canvas to sketch on.

## What it stresses

- `drag` on code that captures the pointer, moves the page around the card, and ignores a shaky click, within a column, across columns, and to one out of view
- `double_click` that edits a card, next to `click`, which only selects it
- a virtual list, which replaces every row on each scroll and each click
- drags that draw on a canvas, checked by the color of its pixels
- saves that finish in the order the user made them

`drag` presses, moves, and releases without a stop, so a script holds the card in the test of the board's scrolling. See item 22 in [`AGENTS.md`](../../AGENTS.md#missing-api-found-by-the-newer-apps).

## Running

```shell
cargo test --test browser
```

The suite has 10 tests.
