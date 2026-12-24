# Invoice builder

An invoice editor whose form posts nested data: a segmented invoice number, a client with an address, line items that the user adds, removes, and reorders, a payment schedule, taxes, terms, tags, and dates. Three buttons post the form to their own addresses, a toolbar button outside the form previews it, and a saved invoice shows exactly the structure the server received.

## What it stresses

- field names with brackets, such as `client[address][city]` and `items[0][qty]`, in every step and assertion that takes a field. A selector reads them as CSS, so the tests write `[name='items[0][qty]']`
- finding a field by its id, its name, or its label: a label that wraps its field or points at it, a hint or a required marker inside a label, two labels for one field, the same label on every row, an id that is another field's name or a link's text, two elements with one id, and `aria-label`, `placeholder`, and `title`, which aren't labels
- checkboxes and radio buttons by their group's name and a value with spaces, quotes, or brackets, and by their labels
- select boxes: values and labels, option groups, a disabled option and a disabled group, two options with one label, a label that is another option's value, and a multiple select given a list
- number, date, month, week, time, and `datetime-local` inputs, `maxlength`, `pattern`, a read-only field, a `<fieldset>` that disables its fields, and a `<datalist>`
- fields whose scripts act while a step types: a deposit that groups its digits, an invoice number that moves the focus from box to box, a schedule that replaces its elements on every key, and a slow lookup that fills other fields
- submitting: `submit()` against `press` on a page with three forms, `formaction`, `formmethod`, and `formnovalidate`, a button with `form`, an `<input type="image">`, Enter in a field, and the browser's own validation
- rows that come back after a failed validation with their old input and an error next to the right row

## Running

```shell
cargo test --test browser
```

The suite has 52 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `finding::the_label_of_every_row_finds_the_first_row` | A field step used the first element with the label's text, even when it wasn't a field |
| `finding::an_assertion_reads_the_field_that_the_step_filled` | A step and an assertion chose different elements for one selector |
| `groups::a_selected_radio_button_fails_assert_radio_not_selected_by_the_groups_name` | `assert_radio_not_selected` passed on an element that isn't a radio button |
| `groups::checking_a_disabled_checkbox_by_its_label_fails` | `check` and `uncheck` by the label of a disabled checkbox passed and changed nothing |
| `groups::checking_by_a_label_with_a_link_in_it_checks_the_box` | `check` by a label's text clicked a link inside the label |
| `groups::a_value_narrows_every_part_of_a_selector_list` | A value narrowed only the last part of a selector list |
| `values::fill_types_into_a_box_that_hands_the_focus_back_when_its_emptied` | `fill` emptied the field and sent an `input` event before it typed |
