# Seat map

A theatre's booking page: a seating chart drawn in SVG that zooms and pans, a tooltip and a menu for each seat, a canvas minimap, a basket that seats are dragged into, and a checkout that reserves the seats in memory. The chart also comes turned, tilted in 3D, in large print, and embedded in frames on a page for partners. The page logs every pointer and mouse event in `window.events` and in its "Pointer log" panel, so the tests check where and how a click landed.

## What it stresses

- clicks on SVG shapes: circles, `<use>` instances, seats in a group with `rotate` and `scale`, a seat half behind a pillar, a number with `pointer-events: none` over each seat, a ring and two L shapes whose middle isn't on the shape, a thin diagonal line, links, labels found by their text, and a button in a `<foreignObject>`
- `click_at` on a canvas, at the first and last pixel, past the edge, on a zoomed chart, on a turned chart, on a chart larger than the window, and inside a scaled pane that scrolls
- `right_click`, `middle_click`, `double_click`, and `with_key_down`, checked by the button, `buttons`, `detail`, and modifier keys of the events that they send
- `hover`: `:hover` styles, a tooltip that follows the mouse, a seat under a transparent layer, and a disabled seat
- `drag`: HTML5 drag and drop with `dataTransfer` between two scrolled lists, a target that appears during the drag, a pan with pointer events, and an SVG seat carried to the basket
- a chart under `rotate`, a 3D transform, CSS `zoom`, a fixed toolbar and a sticky legend, a seat that never stops moving, seats drawn when a transition ends, and `click_at` on a seat inside frames at full and half size
- `assert_visible`, `assert_missing`, and `assert_present` on shapes that are hidden, transparent, empty, or outside of the `viewBox`, attribute assertions on SVG attributes, `assert_count`, `assert_focused` and `keys` on a seat, and `<title>` and `<desc>` text
- a booking from the chart to the order, and the seats taken for the next visitor

## Running

```shell
cargo test --test browser
```

The suite has 60 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `drags::an_offer_dropped_on_a_basket_with_two_seats_carries_its_seat` | `drag` let go before the browser sent `dragover` to the element under the drop |
| `shapes::a_link_with_a_title_is_seen_by_its_text`, `shapes::a_button_with_a_titled_icon_is_pressed_by_its_label` | The text of an element included the `<title>` and `<desc>` of an SVG inside it |
| `shapes::a_horizontal_line_is_visible_and_takes_a_click` | A horizontal or vertical SVG line counted as hidden |
| `transforms::a_link_in_a_frame_that_opens_the_page_around_it_is_quick` | A click in a frame that replaced the page around it waited 5 seconds |
| `pointer::a_position_under_the_toolbar_is_scrolled_out_from_under_it` | `click_at` didn't scroll a spot out from under a fixed or sticky bar |
| `shapes::a_shape_that_isnt_a_link_isnt_seen_as_one` | `assert_see_link` with a CSS selector passed for an element that isn't a link |

## What the tests pin

- `click` uses the middle of a shape's box, so it fails on a ring or an L shape with "a click would miss the element", and names what is in the middle. `click_at` reaches the shape.
- `click_at` counts the pixels of the screen from the corner of the element's box on the screen. On a chart at twice its size a position reaches half as far into the chart, and on a turned chart the corner of the box is outside of the chart.
- `drag` wants its target visible before the drag starts, so a seat is dropped on the slot that the bin fills during the drag.
- `assert_visible` fails for a shape with `opacity: 0` and for one outside of the `viewBox`.
- A click right after a button starts a transition lands where the element is before it moves. `transforms::a_click_as_the_zoom_begins_still_lands_on_its_seat` checks only which seat took the click.
- A click scrolls an `overflow: hidden` container to its element, which a visitor can't. The chart turns that scroll into a pan.
