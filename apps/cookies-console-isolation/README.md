# Cookies, console, and isolation

A preferences site built on cookies, plus pages that write to the console and throw.

## What it stresses

- encrypted cookies, cookies excluded with `EncryptCookies::except`, `HttpOnly`, a cookie limited to a path, and deleting them
- `cookie` on a visit, including values with spaces, semicolons, and Unicode
- `assert_no_console_logs` and `assert_no_javascript_errors` on logs, warnings, throws, timers, clicks, and unhandled rejections, with `should_panic` tests that check they fail
- isolation: 24 tests that each check they start clean and then leave cookies, storage, session data, and console noise behind

## Running

```shell
cargo test --test browser
```

The suite has 101 tests.
