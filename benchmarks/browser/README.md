# Browser testing benchmark: Dusk, Pest and Laravel for Rust

The same 60 browser tests in Laravel Dusk, Pest with Playwright, and Laravel for Rust, which drives Chrome
itself on nunomaduro/rust-framework's `browser-testing-native` branch. In the last recorded runs, Rust took
8.7 s serially, against 17.4 s for Pest and 17.8 s for Dusk. With each tool's defaults, Rust took 1.6 s and
Pest 4.7 s; Dusk runs only serially.

## Run it

On Linux or macOS, this clones the repository, installs everything, and runs the benchmark:

```bash
curl -fsSL https://raw.githubusercontent.com/nunomaduro/rust-framework-browser-testing-qa/main/benchmarks/browser/run.sh | bash
```

In a checkout, run `benchmarks/browser/run.sh`. To install and build without running the benchmark, run
`setup.sh`; `bench.sh` then runs it. The Rust side uses the framework commit that `rust-app/Cargo.toml`
pins, so bump `rev` there to benchmark a newer one. macOS needs Homebrew, and measures only time: CPU and
memory need Linux's cgroups.

Each round runs the tools in a different order. `RUNS=6` gives each tool every position equally often, and
puts it straight after each other tool equally often.

## Layout

| Path | What it is |
| --- | --- |
| `php-app/` | Laravel 13.48 with Pest 5.4 and pest-plugin-browser 5.3. Pages in `routes/web.php`, scenarios in `tests/Pest.php`, 60 tests in `tests/Browser/Batch01Test.php` to `Batch10Test.php`. |
| `dusk-app/` | The same Laravel app with Laravel Dusk 8.9 and the same 60 tests in `tests/Browser/`, run serially against `php artisan serve` on ChromeDriver 159 and the same Chrome headless shell as Rust. |
| `rust-app/` | A Laravel for Rust app on nunomaduro/rust-framework, pinned to a commit of `browser-testing-native` in `Cargo.toml`. Pages in `src/lib.rs`, scenarios and 60 tests in `tests/browser.rs`. |
| `setup.sh` | Installs PHP, Composer, both PHP apps' dependencies, Playwright's Chromium, ChromeDriver and Chrome headless shell, and builds the Rust tests. |
| `bench.sh` | Reruns the benchmark: `RUNS=5 ./bench.sh`, with `CLEAN_BUILD=1` to also time a clean Rust build. |
| `scale.sh` | Times each tool's default mode on 60, 120 and 300 tests: `RUNS=3 ./scale.sh`. |
| `summarize.py` | Turns `raw.csv`, `per-test.csv` and `memory.csv` in `results/` into `results/summary.md`. |

Each suite has 10 batches of 6 tests: 2 × overhead, form, navigation, delayed, isolation.

## Results

Median of 5 runs on one 8-core orb (gVisor, 15 GB RAM), with the framework at `18bd65e`, an older commit than
`rust-app/Cargo.toml` pins now. Every run passed all its tests. [`results/summary.md`](results/summary.md) has
the ranges and versions.

| | Dusk | Pest | Rust |
| --- | --- | --- | --- |
| Serial, 1 worker | 17.79 s | 17.36 s | 8.69 s |
| Defaults: Pest `--parallel` (8 processes), Rust 8 browsers | n/a | 4.68 s | 1.55 s |
| 4 workers | n/a | 5.65 s | 2.42 s |
| 8 workers | n/a | 4.78 s | 1.59 s |
| Cold start, 1 test, whole process | 0.620 s | 2.968 s | 0.135 s |
| Startup with no tests | 0.330 s | 0.649 s | 0.007 s |
| Serial: CPU time | 18.5 s | 23.0 s | 11.6 s |
| Serial: peak memory | 393 MiB | 483 MiB | 220 MiB |

Median time per test in the serial run, measured inside the process (JUnit logs for Dusk and Pest, libtest's
`--report-time` for Rust):

| Scenario | Dusk | Pest | Rust |
| --- | --- | --- | --- |
| Visit plus one assertion | 97 ms | 103 ms | 54 ms |
| Form: text, select, checkbox, textarea, submit, 4 checks | 700 ms | 342 ms | 167 ms |
| Navigation: 2 clicks, back, forward, refresh | 289 ms | 363 ms | 158 ms |
| Content a script adds after 300 ms | 394 ms | 381 ms | 354 ms |
| Isolation | 106 ms | 166 ms | 71 ms |

Rust compile time is not in the suite times: a rebuild after editing a test takes 2.8 s, and `cargo test` with
nothing to build 0.2 s. `bench.sh` runs the test binary directly, and `CLEAN_BUILD=1` also times a clean build.

These runs also timed a fourth tool, since removed. That is why `position` in the CSV files goes up to 4.

### Larger suites

`scale.sh` times each tool's default mode (median of 3):

| Tests | Dusk (serial) | Pest (`--parallel`) | Rust (default) |
| --- | --- | --- | --- |
| 60 | 19.03 s | 4.94 s | 1.56 s |
| 120 | 35.75 s | 6.81 s | 2.83 s |
| 300 | 89.81 s | 15.09 s | 6.92 s |

One Dusk run at 300 tests passed 299. `batches.sh N` writes N tests to the PHP apps; the Rust app has 50
batches and filters them.

## Isolation

In the isolation test, each test checks that it starts with no leftover cookie (on the server and in
`document.cookie`), console message or JavaScript error, and then leaves all three behind for the next test.
All three tools pass it.

Rust's `EncryptCookies` drops cookies it can't decrypt, so a plain cookie that a script sets never
reaches the handler. The apps therefore exclude the `leftover` cookie from encryption and read it
through the framework's cookie API.

## Caveats

- **The browsers differ by version**: Rust and Dusk drive the same Chrome headless shell 159, and Pest drives
  Playwright's own, 161.
- **Dusk runs serially**, so compare it with the others in the serial and cold-start rows.
- **Dusk's assertions don't retry.** Its form test can fail when `press('Send')` returns while the old page
  still shows, so `assertSeeIn('#name', ...)` finds nothing. Its delayed test uses `waitForTextIn`, and its
  isolation test reads ChromeDriver's browser log, since Dusk has no console assertions.
- **Dusk's server isn't in its times**: `php artisan serve` starts before the clock does. Its CPU time and memory
  do count the server.
- **Pest needed a workaround here**: `playwright run-server` exits when its stdin closes, and the
  plugin starts it through Symfony Process, which closes stdin. `php-app/bin/playwright` keeps stdin
  open, and `setup.sh` links `node_modules/.bin/playwright` to it. I didn't check whether this happens outside this orb.
- Pest's `--parallel` splits work by file (10 files of 6 tests). Rust splits it by test.
- PHP boot time (0.65 s) is in Pest's totals, as each run pays it.
