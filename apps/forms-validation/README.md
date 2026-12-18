# Forms and validation

One long sign-up form with every kind of field and rule, a page of disabled and read-only fields, and a page with two forms whose errors stay apart.

## What it stresses

- `fill`, `type_text`, `append`, `select` (single and multiple), `check`, `radio`, and `clear`
- server-side errors next to each field, with old input kept
- disabled, read-only, and indeterminate fields
- two forms on one page keeping their errors apart

## Running

```shell
cargo test --test browser
```

The suite has 104 tests and 3 ignored ones.

## Framework bugs

Each ignored test reproduces a framework bug. Run them with `cargo test --test browser -- --ignored`; they fail until the bug is fixed.

| Test | Bug |
| --- | --- |
| `fields::fill_sets_time_color_and_range_inputs` | [1. `fill` leaves date, time, color, and range inputs unchanged](../../README.md#framework-bugs) |
| `signup::a_birthday_in_the_past_is_accepted` | [1. `fill` leaves date, time, color, and range inputs unchanged](../../README.md#framework-bugs) |
| `signup_rejected::a_birthday_in_the_future_is_rejected` | [1. `fill` leaves date, time, color, and range inputs unchanged](../../README.md#framework-bugs) |
