# Browser testing benchmark

Median of 5 runs, 60 tests per suite.

| Configuration | Pest (Playwright) | Rust (agent-browser) | Rust on Pest's Chrome | Passed (Pest / Rust) |
| --- | --- | --- | --- | --- |
| Serial, 1 worker | 14.67 s | 24.32 s | 20.80 s | 60 / 60 |
| Defaults (Pest --parallel = 8 processes, Rust = 4 browsers) | 3.99 s | 7.70 s |  | 60 / 60 |
| 4 workers each | 4.86 s | 7.81 s | 5.95 s | 60 / 60 |
| 8 workers each | 4.05 s | 6.16 s |  | 60 / 60 |
| Cold start, 1 test | 2.80 s | 0.41 s |  | 1 / 1 |
| Startup, no tests | 0.55 s | 0.01 s |  | 0 / 0 |

## Median time per test, serial run, inside the process

| Scenario | Pest | Rust |
| --- | --- | --- |
| overhead | 76 ms | 129 ms |
| form | 252 ms | 291 ms |
| navigation | 294 ms | 1255 ms |
| delayed | 361 ms | 433 ms |
| isolation | 125 ms | 160 ms |

## Rust compile time (not in the suite times above)

- Clean build: 51.87 s
- Rebuild after editing a test: 1.80 s
- `cargo test` with nothing to build: 0.20 s

## Versions

- PHP 8.4.29, Laravel Framework 13.48.0, Pest Pest Testing Framework 5.4.0
- Playwright 1.66.1, Chrome headless shell chromium_headless_shell-1260
- agent-browser 0.38.1, Chrome chrome-159.0.8154.59
- rustc 1.100.1 (20ddd0171 2026-11-25)
- 8 cores
