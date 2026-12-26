# Browser testing benchmark

Median of 5 runs, 60 tests per suite. Dusk runs only serially.

| | Dusk (ChromeDriver) | Pest (Playwright) | Laravel for Rust |
| --- | --- | --- | --- |
| Serial, 1 worker: time | 17.79 s | 17.36 s | 8.69 s |
| Defaults: time | n/a | 4.68 s | 1.55 s |
| 4 workers: time | n/a | 5.65 s | 2.42 s |
| 8 workers: time | n/a | 4.78 s | 1.59 s |
| Cold start, 1 test: time | 0.620 s | 2.968 s | 0.135 s |
| Startup, no tests: time | 0.330 s | 0.649 s | 0.007 s |
| Serial, 1 worker: CPU time | 18.5 s | 23.0 s | 11.6 s |
| 8 workers: CPU time | n/a | 22.7 s | 10.2 s |
| Serial, 1 worker: peak memory | 393 MiB | 483 MiB | 220 MiB |
| 8 workers: peak memory | n/a | 1352 MiB | 590 MiB |

## Median time per test, serial run, inside the process

| Scenario | Dusk (ChromeDriver) | Pest (Playwright) | Laravel for Rust |
| --- | --- | --- | --- |
| overhead | 97 ms | 103 ms | 54 ms |
| form | 700 ms | 342 ms | 167 ms |
| navigation | 289 ms | 363 ms | 158 ms |
| delayed | 394 ms | 381 ms | 354 ms |
| isolation | 106 ms | 166 ms | 71 ms |

## Lowest to highest run, and that range as a share of the median

| | Dusk (ChromeDriver) | Pest (Playwright) | Laravel for Rust |
| --- | --- | --- | --- |
| Serial, 1 worker: time | 17.50 s to 18.67 s (7%) | 17.30 s to 17.90 s (3%) | 8.61 s to 8.89 s (3%) |
| Defaults: time | n/a | 4.65 s to 4.78 s (3%) | 1.47 s to 1.65 s (11%) |
| 4 workers: time | n/a | 5.52 s to 7.52 s (35%) | 2.33 s to 2.51 s (8%) |
| 8 workers: time | n/a | 4.73 s to 5.09 s (8%) | 1.54 s to 1.62 s (5%) |
| Cold start, 1 test: time | 0.612 s to 0.651 s (6%) | 2.965 s to 3.098 s (5%) | 0.123 s to 0.144 s (16%) |
| Startup, no tests: time | 0.320 s to 0.343 s (7%) | 0.630 s to 0.690 s (9%) | 0.005 s to 0.011 s (83%) |
| Serial, 1 worker: CPU time | 18.1 s to 19.7 s (9%) | 22.9 s to 24.0 s (5%) | 11.4 s to 11.8 s (4%) |
| 8 workers: CPU time | n/a | 22.3 s to 24.2 s (9%) | 9.9 s to 10.4 s (6%) |
| Serial, 1 worker: peak memory | 392 MiB to 403 MiB (3%) | 476 MiB to 484 MiB (2%) | 218 MiB to 220 MiB (1%) |
| 8 workers: peak memory | n/a | 1339 MiB to 1385 MiB (3%) | 588 MiB to 612 MiB (4%) |

## Tests passed

103 of 103 runs passed every test.

## Rust compile time (not in the suite times above)

- Rebuild after editing a test: 2.79 s
- `cargo test` with nothing to build: 0.20 s

## Versions

- Laravel for Rust: rust-framework 18bd65e46a86da8ee3cf0514960b94783f6492ea
- Chrome headless shell for Rust and Dusk: 159.0.8154.112
- Pest Testing Framework 5.4.0, Playwright 1.66.1, its Chromium headless shell 161.0.8219.4
- Laravel Dusk v8.9.0, ChromeDriver 159.0.8154.112
- PHP 8.4.29, Laravel Framework 13.48.0, Node v26.15.1
- rustc 1.100.1 (20ddd0171 2026-11-25)
- 8 cores, Linux 6.1.190+
