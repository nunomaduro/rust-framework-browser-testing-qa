# Responsive and mobile

A mountain hut's guide that adapts to the window. It uses art direction with `<picture>`, `srcset` and `sizes` that pick an image by width, and lazy images. A trails table turns into cards. Components follow their container rather than the window. Phones get a bottom tab bar, touch-sized targets, and filters in a bottom sheet, while wider screens get header links and a popover. A layout mode follows `matchMedia`, and a reduce-motion setting turns off autoplay, transitions, and smooth scrolling.

The image route records every image the browser asks for, so tests check what each size downloads, not only what it shows. Each test opens its page at its size from the start: it visits a blank page, resizes, and only then goes to the page.

## What it stresses

- `resize` before and after load, at both sides of each breakpoint, with `<picture>` and `srcset` swapping images and `matchMedia` listeners firing without a reload
- computed styles the browser decides: fluid `clamp()` type, `::before` labels, container queries, transition durations, and `scroll-behavior`
- hit testing with `elementFromPoint`: a fixed tab bar that must not cover the page's end, and a modal sheet's backdrop
- fragment links and `scroll-margin-top` under a sticky header, a scroll-snap carousel, and `scrollend`
- a `Device` with two and three pixels per pixel, which picks larger `srcset` images, and a visit in dark mode
- no horizontal overflow at 320, 375, and 768 pixels wide

## What it can't test

No step reaches `prefers-reduced-motion`, so the reduce-motion setting stands in for the media query, which `motion::the_browser_asks_for_full_motion_and_a_light_scheme` shows is always off.

## Running

```shell
cargo test --test browser
```

The suite has 109 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `navigation::the_gear_anchor_clears_the_header_on_a_phone` | [11. A click missed an element clipped by a scrolled container or covered by a fixed bar](../../README.md#framework-bugs) |
| `navigation::the_weather_anchor_clears_the_header_on_a_phone` | [8. A click missed a link that wraps across lines](../../README.md#framework-bugs), and [11](../../README.md#framework-bugs) |
