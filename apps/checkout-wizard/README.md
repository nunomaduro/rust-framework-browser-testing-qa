# Multi-step wizard

A four-step checkout kept in the session: account, shipping, payment, and review. A step can't be skipped, the review links back to each step, and the total depends on the answers.

## What it stresses

- guards that send a user back to the first unfinished step
- editing a step from the review and returning straight to it
- prices for every shipping method, country, and gift wrap
- fields that show and hide with the payment method, and placed orders numbered per session

## Running

```shell
cargo test --test browser
```

The suite has 118 tests.

## Framework regressions

These tests reproduced framework bugs that are now fixed, and stay as regression tests.

| Test | Bug |
| --- | --- |
| `account::an_unreached_step_is_not_a_link` | [5. `assert_dont_see_link` matches any element's text, not only links](../../README.md#framework-bugs) |
