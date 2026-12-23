# Browser testing benchmark

Median of 1 runs, 60 tests per suite.

| Configuration | Pest (Playwright) | Rust (agent-browser) | Dusk (ChromeDriver) | Passed (Pest / Rust / Dusk) |
| --- | --- | --- | --- | --- |
| Serial, 1 worker | 11.05 s | 20.40 s | 9.78 s | 60 / 60 / 58 |
| Defaults (Pest --parallel = 8 processes, Rust = 8 browsers) | 2.93 s | 4.30 s |  | 60 / 60 / - |
| 4 workers each | 3.88 s | 5.77 s |  | 60 / 60 / - |
| 8 workers each | 3.38 s | 3.94 s |  | 60 / 60 / - |
| Cold start, 1 test | 2.87 s | 0.57 s | 0.80 s | 1 / 1 / 1 |
| Startup, no tests | 0.41 s | 0.72 s |  | 0 / 0 / - |

## Median time per test, serial run, inside the process

| Scenario | Pest | Rust | Dusk |
| --- | --- | --- | --- |
| overhead | 52 ms | 171 ms | 96 ms |
| form | 160 ms | 511 ms | 194 ms |
| navigation | 168 ms | 456 ms | 80 ms |
| delayed | 343 ms | 462 ms | 346 ms |
| isolation | 70 ms | 218 ms | 43 ms |

## Rust compile time (not in the suite times above)

- Rebuild after editing a test: 1.76 s
- `cargo test` with nothing to build: 0.13 s

## Versions

- PHP 8.5.14, Laravel Framework 13.48.0, Pest Pest Testing Framework 5.4.0
- Playwright 1.66.1, Chrome headless shell chromium_headless_shell-1260
- agent-browser 0.45.1, Chrome headless shell mac_arm-159.0.8154.112
- Laravel Dusk versions : * v8.9.0, ChromeDriver 159.0.8154.112, same Chrome headless shell as Rust
- rustc 1.100.1 (20ddd0171 2026-11-25)
- 14 cores
