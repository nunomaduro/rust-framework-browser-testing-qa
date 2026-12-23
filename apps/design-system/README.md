# Design system

A page that books a workshop with web components: fields, a switch, a rating, tabs, and a room picker whose dialog holds more of the same components, up to four shadow roots deep.

## What it stresses

- steps and assertions that find labels, text, and buttons through nested open shadow roots
- form-associated custom elements: values, validation messages, resets, disabled fieldsets, and values restored by `back`
- `press` on a component whose label is in a slot of the button inside it, enabled and disabled
- text that no slot takes, and default text that a filled slot replaces, which nobody sees
- a switch whose role and state are on the component itself
- a shadow root that the server renders, with a script that brings it to life later

A field is found by its label. Its `name` finds the component, not the input inside it. See item 21 in [`AGENTS.md`](../../AGENTS.md#missing-api-found-by-the-newer-apps).

## Running

```shell
cargo test --test browser
```

The suite has 12 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `gallery::content_without_a_slot_isnt_seen`, `gallery::a_filled_slot_hides_its_default` | [18. Text that no slot takes counted as visible](../../README.md#framework-bugs) |
| `gallery::tabs_show_one_panel`, `gallery::a_disabled_component_cant_be_pressed`, `booking::a_fieldset_disables_components` | [19. A disabled web component counted as enabled](../../README.md#framework-bugs) |
