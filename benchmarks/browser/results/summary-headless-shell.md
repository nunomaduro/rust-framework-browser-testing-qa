# Browser testing benchmark

Median of 5 runs, 60 tests per suite.

| Configuration | Pest (Playwright) | Rust (agent-browser) | Passed (Pest / Rust) |
| --- | --- | --- | --- |
| Serial, 1 worker | 15.44 s | 11.43 s | 60 / 60 |
| Defaults (Pest --parallel = 8 processes, Rust = 8 browsers) | 4.30 s | 1.94 s | 60 / 60 |
| 4 workers each | 5.15 s | 3.01 s | 60 / 60 |
| 8 workers each | 4.36 s | 1.91 s | 60 / 60 |
| Cold start, 1 test | 2.85 s | 0.25 s | 1 / 1 |
| Startup, no tests | 0.59 s | 0.01 s | 0 / 0 |

## Median time per test, serial run, inside the process

| Scenario | Pest | Rust |
| --- | --- | --- |
| overhead | 84 ms | 76 ms |
| form | 274 ms | 240 ms |
| navigation | 312 ms | 220 ms |
| delayed | 368 ms | 391 ms |
| isolation | 135 ms | 113 ms |

## Rust compile time (not in the suite times above)

- Rebuild after editing a test: 1.79 s
- `cargo test` with nothing to build: 0.20 s

## Versions

- PHP 8.4.29, Laravel Framework 13.48.0, Pest Pest Testing Framework 5.4.0
- Playwright 1.66.1, Chrome headless shell chromium_headless_shell-1260
- agent-browser 0.38.1, Chrome headless shell linux-159.0.8154.112
- rustc 1.100.1 (20ddd0171 2026-11-25)
- 8 cores
