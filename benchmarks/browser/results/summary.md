# Browser testing benchmark

Median of 5 runs, 60 tests per suite. Dusk runs only serially.

| | Rust, new driver | Rust, agent-browser | Pest (Playwright) | Dusk (ChromeDriver) |
| --- | --- | --- | --- | --- |
| Serial, 1 worker: time | 8.69 s | 17.52 s | 17.36 s | 17.79 s |
| Defaults: time | 1.55 s | 2.63 s | 4.68 s | n/a |
| 4 workers: time | 2.42 s | 4.31 s | 5.65 s | n/a |
| 8 workers: time | 1.59 s | 2.66 s | 4.78 s | n/a |
| Cold start, 1 test: time | 0.135 s | 0.289 s | 2.968 s | 0.620 s |
| Startup, no tests: time | 0.007 s | 0.006 s | 0.649 s | 0.330 s |
| Serial, 1 worker: CPU time | 11.6 s | 19.0 s | 23.0 s | 18.5 s |
| 8 workers: CPU time | 10.2 s | 16.1 s | 22.7 s | n/a |
| Serial, 1 worker: peak memory | 220 MiB | 281 MiB | 483 MiB | 393 MiB |
| 8 workers: peak memory | 590 MiB | 737 MiB | 1352 MiB | n/a |

## Median time per test, serial run, inside the process

| Scenario | Rust, new driver | Rust, agent-browser | Pest (Playwright) | Dusk (ChromeDriver) |
| --- | --- | --- | --- | --- |
| overhead | 54 ms | 105 ms | 103 ms | 97 ms |
| form | 167 ms | 499 ms | 342 ms | 700 ms |
| navigation | 158 ms | 444 ms | 363 ms | 289 ms |
| delayed | 354 ms | 417 ms | 381 ms | 394 ms |
| isolation | 71 ms | 152 ms | 166 ms | 106 ms |

## Lowest to highest run, and that range as a share of the median

| | Rust, new driver | Rust, agent-browser | Pest (Playwright) | Dusk (ChromeDriver) |
| --- | --- | --- | --- | --- |
| Serial, 1 worker: time | 8.61 s to 8.89 s (3%) | 17.00 s to 17.85 s (5%) | 17.30 s to 17.90 s (3%) | 17.50 s to 18.67 s (7%) |
| Defaults: time | 1.47 s to 1.65 s (11%) | 2.58 s to 2.74 s (6%) | 4.65 s to 4.78 s (3%) | n/a |
| 4 workers: time | 2.33 s to 2.51 s (8%) | 4.24 s to 4.40 s (4%) | 5.52 s to 7.52 s (35%) | n/a |
| 8 workers: time | 1.54 s to 1.62 s (5%) | 2.64 s to 2.86 s (8%) | 4.73 s to 5.09 s (8%) | n/a |
| Cold start, 1 test: time | 0.123 s to 0.144 s (16%) | 0.281 s to 0.300 s (7%) | 2.965 s to 3.098 s (5%) | 0.612 s to 0.651 s (6%) |
| Startup, no tests: time | 0.005 s to 0.011 s (83%) | 0.006 s to 0.011 s (75%) | 0.630 s to 0.690 s (9%) | 0.320 s to 0.343 s (7%) |
| Serial, 1 worker: CPU time | 11.4 s to 11.8 s (4%) | 18.3 s to 19.7 s (7%) | 22.9 s to 24.0 s (5%) | 18.1 s to 19.7 s (9%) |
| 8 workers: CPU time | 9.9 s to 10.4 s (6%) | 15.4 s to 16.6 s (7%) | 22.3 s to 24.2 s (9%) | n/a |
| Serial, 1 worker: peak memory | 218 MiB to 220 MiB (1%) | 276 MiB to 287 MiB (4%) | 476 MiB to 484 MiB (2%) | 392 MiB to 403 MiB (3%) |
| 8 workers: peak memory | 588 MiB to 612 MiB (4%) | 731 MiB to 746 MiB (2%) | 1339 MiB to 1385 MiB (3%) | n/a |

## Tests passed

144 of 144 runs passed every test.

## Rust compile time (not in the suite times above)

- Rebuild after editing a test: 2.79 s with the new driver, 2.85 s with agent-browser
- `cargo test` with nothing to build: 0.20 s with the new driver, 0.21 s with agent-browser

## Versions

- Rust, new driver: rust-framework 18bd65e46a86da8ee3cf0514960b94783f6492ea
- Rust, agent-browser: rust-framework 105d370446ce3e944d3f6207b24b2f416eb5d5d7, agent-browser 0.45.1
- Chrome headless shell for both and Dusk: 159.0.8154.112
- Pest Testing Framework 5.4.0, Playwright 1.66.1, its Chromium headless shell 161.0.8219.4
- Laravel Dusk v8.9.0, ChromeDriver 159.0.8154.112
- PHP 8.4.29, Laravel Framework 13.48.0, Node v26.15.1
- rustc 1.100.1 (20ddd0171 2026-11-25)
- 8 cores, Linux 6.1.190+
