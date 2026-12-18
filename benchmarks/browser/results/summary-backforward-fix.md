# Browser testing benchmark

Median of 5 runs, 60 tests per suite.

| Configuration | Pest (Playwright) | Rust (agent-browser) | Rust on Pest's Chrome | Passed (Pest / Rust) |
| --- | --- | --- | --- | --- |
| Serial, 1 worker | 14.98 s | 14.47 s | 10.70 s | 60 / 60 |
| Defaults (Pest --parallel = 8 processes, Rust = 4 browsers) | 4.04 s | 5.42 s |  | 60 / 60 |
| 4 workers each | 4.92 s | 5.22 s | 2.94 s | 60 / 60 |
| 8 workers each | 4.14 s | 5.38 s |  | 60 / 60 |
| Cold start, 1 test | 2.83 s | 0.42 s |  | 1 / 1 |
| Startup, no tests | 0.57 s | 0.01 s |  | 0 / 0 |

## Median time per test, serial run, inside the process

| Scenario | Pest | Rust |
| --- | --- | --- |
| overhead | 78 ms | 127 ms |
| form | 263 ms | 295 ms |
| navigation | 301 ms | 268 ms |
| delayed | 365 ms | 435 ms |
| isolation | 129 ms | 164 ms |

## Rust compile time (not in the suite times above)

- Rebuild after editing a test: 1.89 s
- `cargo test` with nothing to build: 0.23 s

## Versions

- PHP 8.4.29, Laravel Framework 13.48.0, Pest Pest Testing Framework 5.4.0
- Playwright 1.66.1, Chrome headless shell chromium_headless_shell-1260
- agent-browser 0.38.1, Chrome chrome-159.0.8154.59
- rustc 1.100.1 (20ddd0171 2026-11-25)
- 8 cores
