# Browser testing benchmark

Median of 5 runs, 60 tests per suite.

| Configuration | Pest (Playwright) | Rust (agent-browser) | Dusk (ChromeDriver) | Passed (Pest / Rust / Dusk) |
| --- | --- | --- | --- | --- |
| Serial, 1 worker | 15.42 s | 11.28 s | 14.24 s | 60 / 60 / 59/60 |
| Defaults (Pest --parallel = 8 processes, Rust = 8 browsers) | 4.42 s | 1.92 s |  | 60 / 60 / - |
| 4 workers each | 7.14 s | 3.11 s |  | 60 / 60 / - |
| 8 workers each | 4.28 s | 1.92 s |  | 60 / 60 / - |
| Cold start, 1 test | 2.86 s | 0.26 s | 0.57 s | 1 / 1 / 1 |
| Startup, no tests | 0.57 s | 0.01 s |  | 0 / 0 / - |

## Median time per test, serial run, inside the process

| Scenario | Pest | Rust | Dusk |
| --- | --- | --- | --- |
| overhead | 84 ms | 76 ms | 83 ms |
| form | 273 ms | 243 ms | 465 ms |
| navigation | 316 ms | 216 ms | 207 ms |
| delayed | 368 ms | 390 ms | 366 ms |
| isolation | 137 ms | 110 ms | 78 ms |

## Rust compile time (not in the suite times above)

- Rebuild after editing a test: 2.09 s
- `cargo test` with nothing to build: 0.24 s

## Versions

- PHP 8.4.29, Laravel Framework 13.48.0, Pest Pest Testing Framework 5.4.0
- Playwright 1.66.1, Chrome headless shell chromium_headless_shell-1260
- agent-browser 0.38.1, Chrome headless shell linux-159.0.8154.112
- Laravel Dusk versions : * v8.9.0, ChromeDriver 159.0.8154.112, same Chrome headless shell as Rust
- rustc 1.100.1 (20ddd0171 2026-11-25)
- 8 cores
