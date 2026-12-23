# Booking

A guesthouse: a calendar where two clicks pick a range of nights, a booking form, and a list of bookings. The form's fields are named `id`, `name`, `action`, `submit`, and `children`, and a set of pages runs scripts that name their variables after browser globals.

## What it stresses

- fields that hide their form's own properties, for every step and assertion that reads the form
- scripts that declare `navigation`, `history`, `Event`, `Map`, or a fake clock with `const`, `var`, `class`, and `function`, for every kind of step on the page, and `back` and `forward` away from it
- a range picker with hover previews, which stops at a night that's taken
- labels that wrap their select or text area
- dates that move with `travel_to` and `travel`
- several forms on a page that share their field names

## Running

```shell
cargo test --test browser
```

The suite has 18 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `form::a_family_books_at_once`, `form::assertions_read_the_form_itself` | [13. A field named `children` broke text lookups](../../README.md#framework-bugs) |
| `scripts::a_script_with_constants`, `scripts::a_script_with_vars`, `scripts::a_script_with_classes`, `scripts::a_script_with_functions`, `scripts::a_script_with_a_fake_clock` | [14. A page's own `navigation` or `Map` broke steps](../../README.md#framework-bugs) |
| Every test in `scripts` | [16. The text of a label included the options of the select inside it](../../README.md#framework-bugs) |
