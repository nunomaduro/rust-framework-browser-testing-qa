# Seat map

A theatre's booking page: a seating chart drawn in SVG that zooms and pans, a tooltip and a menu for each seat, a canvas minimap, a basket that seats are dragged into, and a checkout that reserves the seats in memory. The chart also comes turned, tilted in 3D, in large print, and embedded in frames on a page for partners. The page logs every pointer and mouse event in `window.events` and in its "Pointer log" panel, so the tests check where and how a click landed.

## What it stresses

- clicks on SVG shapes: circles, `<use>` instances, seats in a group with `rotate` and `scale`, a seat half behind a pillar, a number with `pointer-events: none` over each seat, a ring and two L shapes whose middle isn't on the shape, a thin diagonal line, links, labels found by their text, and a button in a `<foreignObject>`
- `click_at` on a canvas, at the first and last pixel, past the edge, on a zoomed chart, on a turned chart, on a chart larger than the window, and inside a scaled pane that scrolls
- `right_click`, `middle_click`, `double_click`, and `with_key_down`, checked by the button, `buttons`, `detail`, and modifier keys of the events that they send
- `hover`: `:hover` styles, a tooltip that follows the mouse, a seat under a transparent layer, and a disabled seat
- `drag`: HTML5 drag and drop with `dataTransfer` between two scrolled lists, a target that appears during the drag, a pan with pointer events, and an SVG seat carried to the basket
- a chart under `rotate`, a 3D transform, CSS `zoom`, a fixed toolbar and a sticky legend, a seat that never stops moving, seats drawn when a transition ends, and frames at full and half size
- `assert_visible`, `assert_missing`, and `assert_present` on shapes that are hidden, transparent, empty, or outside of the `viewBox`, attribute assertions on SVG attributes, `assert_count`, `assert_focused` and `keys` on a seat, and `<title>` and `<desc>` text
- a booking from the chart to the order, and the seats taken for the next visitor

## Running

```shell
cargo test --test browser
```

The suite has 60 tests, 9 of them ignored.

## Framework bugs

The ignored tests fail at the pinned commit. Run them with `cargo test --test browser -- --ignored`. Paths are in the framework's `src/testing/browser/`.

| Test | Bug |
| --- | --- |
| `transforms::a_seat_of_a_chart_in_a_frame_at_half_size_takes_a_click`, `transforms::a_seat_of_a_chart_in_a_frame_with_css_zoom_takes_a_click` | 1. A click inside a scaled iframe lands as if the frame weren't scaled |
| `drags::an_offer_dropped_on_a_basket_with_two_seats_carries_its_seat` | 2. `drag` lets go before the browser sends `dragover` to the element under the drop |
| `shapes::a_link_with_a_title_is_seen_by_its_text`, `shapes::a_button_with_a_titled_icon_is_pressed_by_its_label` | 3. The text of an element includes the `<title>` and `<desc>` of an SVG inside it |
| `shapes::a_horizontal_line_is_visible_and_takes_a_click` | 4. A horizontal or vertical SVG line counts as hidden |
| `transforms::a_link_in_a_frame_that_opens_the_page_around_it_is_quick` | 5. A click in a frame that replaces the page around it, or removes the frame, waits 5 seconds |
| `pointer::a_position_under_the_toolbar_is_scrolled_out_from_under_it` | 6. `click_at` doesn't scroll a spot out from under a fixed or sticky bar |
| `shapes::a_shape_that_isnt_a_link_isnt_seen_as_one` | 7. `assert_see_link` with a CSS selector passes for an element that isn't a link |

### 1. A click inside a scaled iframe lands as if the frame weren't scaled

```html
<iframe id="f" src="/inner" style="width: 400px; height: 200px; border: 0; transform: scale(.5); transform-origin: 0 0"></iframe>
<!-- /inner -->
<button style="position: absolute; left: 0; top: 0; width: 300px; height: 150px" onclick="this.textContent = 'Done'">Go</button>
<button style="position: absolute; left: 300px; top: 150px" onclick="this.textContent = 'Wrong'">Other</button>
```

`within_frame("#f", |frame| frame.press("Go"))` passes and clicks "Other". With the button at `left: 300px; top: 150px` alone, the step fails with "a click would miss the element, and land on `<body>` instead". The same happens with `zoom: .5` on the frame, and with a frame inside an element with `zoom: 2`.

`outside` in `page.js:272` adds the frame's position to a point of the frame's page, and ignores the frame's scale. Scale the point first, by `box.width / element.offsetWidth` and `box.height / element.offsetHeight`, or take the point from `DOM.getContentQuads`, which also covers a rotated frame.

### 2. `drag` lets go before the browser sends `dragover` to the element under the drop

```html
<div id="src" draggable="true" style="width: 80px; height: 40px">Card</div>
<div id="dst" style="width: 200px; height: 40px; margin-top: 400px"></div>
<script>
    src.addEventListener('dragstart', (event) => event.dataTransfer.setData('text/plain', 'card'));
    dst.addEventListener('dragover', (event) => event.preventDefault());
    dst.addEventListener('drop', (event) => (document.title = 'dropped'));
</script>
```

`drag("#src", "#dst")` passes and nothing is dropped: the page gets `dragenter` on `#dst` and then `dragend`. With `margin-top: 60px` the drop arrives. The browser sends only `dragenter` for the first move over an element, and `dragover` from the second. `drag` in `driver.rs:388` moves in 10 steps and releases at once (`driver.rs:394`), so when the ninth step isn't over the same element as the tenth, the target never gets a `dragover` to accept the drop in. Under a real mouse the browser keeps sending `dragover` while the mouse rests. Send one more `mouseMoved` at the end point before `mouseReleased`.

### 3. The text of an element includes the `<title>` and `<desc>` of an SVG inside it

```html
<button><svg width="16" height="16"><title>Bin</title><path d="M2 4h10"/></svg> Clear basket</button>
<svg><a href="/circle"><title>See the view</title><text y="20">Circle</text></a></svg>
```

`press("Clear basket")` and `click("Clear basket")` fail with "no element matches", and `assert_see_link("Circle")` fails. `skipped` in `page.js:49` lists the elements whose text `textOf` (`page.js:62`) leaves out, without an SVG's `<title>`, `<desc>`, and `<metadata>`. Add `svg title, svg desc, svg metadata` to it. `assert_see` already doesn't see that text, since those elements have no box.

### 4. A horizontal or vertical SVG line counts as hidden

```html
<svg width="200" height="40"><line id="aisle" x1="10" y1="20" x2="190" y2="20" stroke="black" stroke-width="8"/></svg>
```

`assert_visible("#aisle")` fails, and `click("#aisle")` fails with "the element matching `#aisle` isn't visible and enabled". The box of a shape leaves out its stroke, so the box of this line has no height, and `hasBox` in `page.js:152` wants a width and a height. The same goes for `<path d="M10 20 H190">`. For an SVG shape, accept a box with a width or a height.

### 5. A click in a frame that replaces the page around it, or removes the frame, waits 5 seconds

```html
<iframe id="f" src="/inner"></iframe>
<!-- /inner -->
<a href="/next" target="_top">Leave</a>
```

`within_frame("#f", |frame| frame.press("Leave"))` takes 5 seconds, and so does a button in the frame that removes the frame. After the click, `settle` in `page.rs:474` asks the frame's page whether it's still navigating. The frame is gone, so `evaluate` in `driver.rs:571` answers "the frame is still loading" until the 5 seconds are over. Stop waiting when the frame was detached or the page around it was replaced.

### 6. `click_at` doesn't scroll a spot out from under a fixed or sticky bar

```html
<div style="position: fixed; top: 0; left: 0; right: 0; height: 60px; background: #333"></div>
<div id="box" style="width: 300px; height: 300px; margin-top: 30px"></div>
<div style="height: 2000px"></div>
```

`click_at("#box", 10, 10)` fails with "a click would miss the element, and land on `<div>` instead", where `click("#box")` scrolls. `click_at` in `driver.rs:331` scrolls with `DOM.scrollIntoViewIfNeeded`, which leaves a spot that is in the window where it is, and `steadyPoint` in `page.js:332` reveals the element only without a position. When the spot isn't reached, scroll it to the middle of the window.

### 7. `assert_see_link` with a CSS selector passes for an element that isn't a link

`assert_see_link("#section-stalls")` passes for a `<path id="section-stalls">`, and `assert_dont_see_link("#section-stalls")` fails. `links` in `page.js:212` returns whatever a CSS or `@name` selector finds. Keep only the elements that match `a, [role=link]`.

## What the tests pin

- `click` uses the middle of a shape's box, so it fails on a ring or an L shape with "a click would miss the element", and names what is in the middle. `click_at` reaches the shape.
- `click_at` counts the pixels of the screen from the corner of the element's box on the screen. On a chart at twice its size a position reaches half as far into the chart, and on a turned chart the corner of the box is outside of the chart.
- `drag` wants its target visible before the drag starts, so a seat is dropped on the slot that the bin fills during the drag.
- `assert_visible` passes for a shape with `opacity: 0` and for one outside of the `viewBox`.
- A click right after a button starts a transition lands where the element is before it moves. `transforms::a_click_as_the_zoom_begins_still_lands_on_its_seat` checks only which seat took the click.
- A click scrolls an `overflow: hidden` container to its element, which a visitor can't. The chart turns that scroll into a pan.
