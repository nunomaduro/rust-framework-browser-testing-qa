# Browser testing benchmark: Dusk, Pest and Laravel for Rust

On nunomaduro/rust-framework's `browser-testing` branch (pinned in `rust-app/Cargo.toml`), Laravel for Rust
runs the same 60 browser tests faster than Pest in every configuration: 1.9 s against 4.3 s with each
tool's defaults, and 11.4 s against 15.4 s serially.

The changes: `back` and `forward` wait for the page, not a fixed 500 ms; tests run on Chrome headless
shell; and the default runs one browser per core, at most 8, up from at most 4. Earlier numbers are in
`results/*-before-fix.*` (agent-browser's `back`) and `results/*-backforward-fix.*` (full Chrome).

## Run it

On Linux or macOS, this clones the repository, installs everything, and runs the benchmark:

```bash
curl -fsSL https://raw.githubusercontent.com/nunomaduro/rust-framework-browser-testing-qa/main/benchmarks/browser/run.sh | bash
```

In a checkout, run `benchmarks/browser/run.sh`. It compares Pest, Dusk, and two versions of Laravel for
Rust: the new driver, which controls Chrome itself, and the one that runs agent-browser. `setup.sh` pins
both commits. macOS needs Homebrew, and measures only time: CPU and memory need Linux's cgroups.

## Layout

| Path | What it is |
| --- | --- |
| `php-app/` | Laravel 13.48 with Pest 5.4 and pest-plugin-browser 5.3. Pages in `routes/web.php`, scenarios in `tests/Pest.php`, 60 tests in `tests/Browser/Batch01Test.php` to `Batch10Test.php`. |
| `dusk-app/` | The same Laravel app with Laravel Dusk 8.9 and the same 60 tests in `tests/Browser/`, run serially against `php artisan serve` on ChromeDriver 159 and the same Chrome headless shell as Rust. |
| `rust-app/` | A Laravel for Rust app on nunomaduro/rust-framework, pinned to a commit of `browser-testing-native` in `Cargo.toml`. Pages in `src/lib.rs`, scenarios and 60 tests in `tests/browser.rs`. |
| `setup.sh` | Installs PHP, Composer, both apps' dependencies, Playwright's Chromium and agent-browser's Chrome. |
| `bench.sh` | Reruns the benchmark: `RUNS=5 ./bench.sh`, with `CLEAN_BUILD=1` to also time a clean Rust build. |
| `summarize.py` | Turns `results/raw.csv` and `results/per-test.csv` into `results/summary.md`. |

Each suite has 10 batches of 6 tests: 2 × overhead, form, navigation, delayed, isolation.

## Results

Median of 5 runs on one 8-core orb (gVisor, 15 GB RAM). All runs passed 60 of 60 on both sides.

| Configuration | Pest (Playwright) | Rust now | Rust before the changes |
| --- | --- | --- | --- |
| Serial, 1 worker | 15.44 s | 11.43 s | 24.32 s |
| Defaults: Pest `--parallel` (8 processes); Rust 8 browsers now, 4 before | 4.30 s | 1.94 s | 7.70 s |
| 4 workers each | 5.15 s | 3.01 s | 7.81 s |
| 8 workers each | 4.36 s | 1.91 s | 6.16 s |
| Cold start, 1 test, whole process | 2.85 s | 0.25 s | 0.41 s |
| Startup with no tests | 0.59 s | 0.01 s | 0.01 s |

Median time per test in the serial run, measured inside the process (Pest's JUnit log, libtest's `--report-time`):

| Scenario | Pest | Rust now | Rust before |
| --- | --- | --- | --- |
| Visit plus one assertion | 84 ms | 76 ms | 129 ms |
| Form: text, select, checkbox, textarea, submit, 4 checks | 274 ms | 240 ms | 291 ms |
| Navigation: 2 clicks, back, forward, refresh | 312 ms | 220 ms | 1,255 ms |
| Content a script adds after 300 ms | 368 ms | 391 ms | 433 ms |
| Isolation | 135 ms | 113 ms | 160 ms |

Rust compile time is not in the suite times: a clean build takes 51.9 s, a rebuild after editing a
test 1.8 s, and `cargo test` with nothing to build 0.2 s. `bench.sh` runs the test binary directly.

## Where the time went

- agent-browser's `back` and `forward` run `history.back()` and then sleep a fixed 500 ms. The framework
  now runs `history.go` from its `page.js` and waits until the history entry changes and the page has
  loaded, about 20 ms. It also clears the "navigating" flag on a page Chrome restores from its
  back-forward cache, which made the next non-navigating click wait 5 s.
- agent-browser installs full Chrome. The framework now requires Chrome headless shell, Playwright's
  choice too, and keeps full Chrome only for `BROWSER_HEADED` and `BROWSER_DEBUG`.
- The default ran at most 4 browsers. With the shell on 8 cores: 2 browsers 5.9 s, 4 3.0 s, 6 2.2 s,
  8 1.9 s, 12 1.8 s, 16 1.8 s. Each browser takes about 420 MB, so the default is now one per core, at most 8.
- Rust still starts each test's browser context with about six CLI calls, about 90 ms. Delayed content
  is the one scenario where Rust is slower, by about 20 ms. Its assertions retry every 25 ms, each
  retry a new CLI call; that is a likely cause, not a measured one.

## Isolation

Both sides pass the isolation test, in which each test checks that it starts with no leftover
cookie (on the server and in `document.cookie`), console message or JavaScript error, and then leaves
all three behind for the next test. A temporary control test confirmed that both sides detect all three
leftovers within one test.

Rust's `EncryptCookies` drops cookies it can't decrypt, so a plain cookie that a script sets never
reaches the handler. Both apps therefore exclude the `leftover` cookie from encryption and read it
through the framework's cookie API.

## Caveats

- **The browsers differ by version**: both sides now use Chrome headless shell, 159 for Rust and 161 for Pest.
- **Rust leaves its browsers running** for two minutes after a run, by design, so back-to-back runs pile
  up Chromes. One early default run took 23.7 s with leftovers around, against a 7.7 s median.
  `bench.sh` stops them after every run.
- **Pest needed a workaround here**: `playwright run-server` exits when its stdin closes, and the
  plugin starts it through Symfony Process, which closes stdin. `php-app/bin/playwright` keeps stdin
  open, and `setup.sh` links `node_modules/.bin/playwright` to it. I didn't check whether this happens outside this orb.
- Pest's `--parallel` splits work by file (10 files of 6 tests). Rust splits it by test.
- The orb runs in gVisor, where starting a process costs more than on a laptop. That probably hurts the
  Rust side more, since it starts one CLI process for every browser command.
- PHP boot time (0.55 s) is in Pest's totals, as each run pays it.

## Laravel Dusk (serial)

Same session as the numbers above, median of 5 runs: Dusk 14.24 s, Pest 15.42 s, Rust 11.28 s.
Dusk's cold start is 0.57 s, but that excludes `php artisan serve`, which runs for the whole benchmark.

| Scenario | Pest | Rust | Dusk |
| --- | --- | --- | --- |
| Visit plus one assertion | 84 ms | 76 ms | 83 ms |
| Form | 273 ms | 243 ms | 465 ms |
| Navigation | 316 ms | 216 ms | 207 ms |
| Content a script adds after 300 ms | 368 ms | 390 ms | 366 ms |
| Isolation | 137 ms | 110 ms | 78 ms |

Dusk's assertions don't retry. One of the 300 Dusk form tests failed: after `press('Send')`, the old
page still showed, so `assertSeeIn('#name', ...)` found nothing. Its delayed test uses
`waitForTextIn`, and its isolation test reads ChromeDriver's browser log, since Dusk has no console
assertions, which is one reason that test is cheaper.

## Larger suites

`RUNS=3 ./scale.sh` times each tool's default mode on 60, 120 and 300 tests (median of 3):

| Tests | Dusk (serial) | Pest (`--parallel`) | Rust (default) |
| --- | --- | --- | --- |
| 60 | 13.76 s | 4.14 s | 1.84 s |
| 120 | 27.26 s | 6.09 s | 3.42 s |
| 300 | 68.39 s | 13.17 s | 8.11 s |

One Dusk run at 60 tests passed 59: the same form test whose assertion doesn't wait for the new page.
`batches.sh N` writes N tests to the PHP apps; the Rust app has 50 batches and filters them.
