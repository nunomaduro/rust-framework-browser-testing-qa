# State of the art

Compares Laravel for Rust's browser testing API with `playwright-rs`, `chromiumoxide`, `viewpoint-test`, `thirtyfour`, and `headless_chrome`, on the same 100 tests of the same app.

**With 8 workers, Laravel ties `chromiumoxide` for the fastest suite, at about 5 seconds. With 1 worker it's third: `chromiumoxide` takes 23% less time and `playwright-rs` 17% less.** Laravel needs the least test code, and prints the most when a test fails.

These numbers are **one round** on framework commit `45665ab`, so treat differences of a few percent as noise. An earlier run on `62f9276`, stopped after 3 to 4 rounds of the suites, ranks the tools the same way, except that `chromiumoxide` led Laravel by 6% at 8 workers.

## Run it again

Install the tools once. `cargo` must be on the `PATH`.

```shell
npm i -g agent-browser@0.45.1
npx @puppeteer/browsers@3.3.3 install chrome-headless-shell@159.0.8154.112 --path ~/.agent-browser/browsers
```

On Linux, `agent-browser install --with-deps` adds the system libraries Chrome needs. Then, from this directory:

```shell
python3 bench.py all 1               # one round on the latest commit of `browser-testing`, about 45 minutes
python3 bench.py all                 # five rounds, about two hours
python3 bench.py all 1 a598b21b      # another branch or commit
```

`all` fetches the framework, checks that every tool works, and writes `results/<commit>/report.md` with the machine, the versions, and the tables. Set `TOOLS=laravel,chromiumoxide` to leave tools out: `headless_chrome` takes more than half of the time. Run `python3 bench.py` for the single commands. Keep the machine idle meanwhile.

When a new framework commit changes the API, fix `generate.py` or `app/`, and run `python3 generate.py`, which needs `rustfmt`. When it needs a newer `agent-browser` or Chrome, `check` fails and prints the install command.

## Speed

| | Laravel | `playwright-rs` | `chromiumoxide` | `viewpoint-test` | `thirtyfour` | `headless_chrome` |
| --- | --- | --- | --- | --- | --- | --- |
| 100 tests, 8 workers | 4.8 s | 6.7 s | 5.0 s | 5.4 s | 10.7 s | 47.5 s |
| 100 tests, 1 worker | 31.4 s | 26.0 s | 24.1 s | 34.2 s | 70.5 s | 509 s |
| Median short test | 100 ms | 106 ms | 74 ms | 66 ms | 387 ms | 1,914 ms |
| Median medium test | 268 ms | 192 ms | 209 ms | 390 ms | 642 ms | 5,049 ms |
| Median long test | 717 ms | 537 ms | 504 ms | 774 ms | 1,158 ms | 11,557 ms |
| Process start to first step | 239 ms | 447 ms | 116 ms | 89 ms | 268 ms | 719 ms |
| One step, of 200 fills and checks | 33.4 ms | 4.0 ms | 21.8 ms | 77.9 ms | 44.4 ms | 624 ms |
| Peak memory, 8 workers | 764 MB | 617 MB | 412 MB | 411 MB | 835 MB | 402 MB |
| Peak memory, 1 worker | 290 MB | 384 MB | 273 MB | 260 MB | 287 MB | 315 MB |
| Clean compile | 143 s | 49 s | 117 s | 78 s | 66 s | 129 s |
| Compile after editing a test | 9.1 s | 16.2 s | 14.6 s | 20.3 s | 10.2 s | 2.2 s |

The test medians are at 1 worker. Laravel's compile times include the framework and the app; the other suites don't compile the app, and its server takes about 2 minutes more.

### Laravel gains more from parallel runs than Playwright

| | Laravel | `playwright-rs` | `chromiumoxide` | `viewpoint-test` | `thirtyfour` | `headless_chrome` |
| --- | --- | --- | --- | --- | --- | --- |
| Speedup from 8 workers | 6.6× | 3.9× | 4.8× | 6.3× | 6.6× | 10.7× |

`playwright-rs` is faster at 1 worker and slower at 8. Laravel gives each worker its own `agent-browser` daemon and Chrome, which also costs it memory. The `playwright-rs` suite sends every worker through one Playwright server, on Node, and one Chrome. The shared server is the likely limit, but that hasn't been tested: `viewpoint-test` shares one Chrome too, and still speeds up 6.3×.

### Where Laravel's time goes

A 1-worker run starts 2,094 `agent-browser` processes, one per browser command, which take 29.8 of its 34.9 seconds. Timing them slowed the run by 3.5 seconds.

| Commands | Count | Median | Total |
| --- | --- | --- | --- |
| `click` | 162 | 42 ms | 7.3 s |
| `fill` | 90 | 51 ms | 4.7 s |
| `check`, `uncheck`, `select`, `upload` | 41 | 43 to 61 ms | 2.2 s |
| A new browser context for each test, 5 commands | 497 | 3 to 38 ms | 5.0 s |
| `open` and `reload` | 110 | 17 to 22 ms | 2.6 s |
| Scripts that find elements, check the page, and wait for it | 1,067 | 6 to 8 ms | 7.5 s |

**Starting the processes is a small part.** `agent-browser --version` takes 1.5 ms and a trivial script 3.2 ms, process included. About 60% of the time is in `agent-browser`'s own input commands and in opening contexts. Why a `fill` takes 50 ms inside `agent-browser` hasn't been profiled.

## Reliability

| Failed tests | Laravel | `playwright-rs` | `chromiumoxide` | `viewpoint-test` | `thirtyfour` | `headless_chrome` |
| --- | --- | --- | --- | --- | --- | --- |
| `45665ab`, 1 round | 0 of 200 | 0 of 200 | 0 of 200 | 0 of 200 | 0 of 200 | 0 of 200 |
| `62f9276`, 3 to 4 rounds | 0 of 700 | 0 of 700 | 0 of 700 | 1 of 800 | 4 of 800 | 0 of 700 |
| Processes left 3 s after a run, 8 workers | 64 | 0 | 0 | 0 | 0 | 0 |

- `viewpoint-test` failed once with `wait error: timeout after 30s`.
- `thirtyfour` failed three times with `stale element reference` and once with an inspector error from ChromeDriver.
- Laravel leaves its browsers open on purpose. They close after two idle minutes.

## Authoring

| | Laravel | `playwright-rs` | `chromiumoxide` | `viewpoint-test` | `thirtyfour` | `headless_chrome` |
| --- | --- | --- | --- | --- | --- | --- |
| Lines of test code | 1,069 | 1,913 | 1,285 | 2,469 | 2,705 | 1,285 |
| Lines of support code | 1 | 96 | 189 | 93 | 95 | 163 |
| To install, besides the crate | `agent-browser` and Chrome headless shell | Playwright's browsers, with a small program you add | Chrome | Chrome | Chrome; it downloads ChromeDriver | Chrome |

Lines leave out blanks and comments. Every tool but Laravel also needs code that starts the app with a clean database for each test, which is 33 of its support lines.

The same broken assertion, `Welcome back, Taylor` after a failed login, prints:

- **Laravel**: ``the browser step `assert_see("Welcome back, Taylor")` failed: expected to see `Welcome back, Taylor`, but it isn't on the page or isn't visible``, then the URL, a screenshot's path, the page's accessibility tree, and the test's line
- **`playwright-rs`**: `Assertion timeout: Expected element 'internal:text="Welcome back, Taylor"i >> nth=0' to be visible, but it was not visible after 5s`
- **`viewpoint-test`**: `Element should be visible`, `Expected: visible`, `Actual: hidden`, without the text
- **`thirtyfour`**: `no such element: element(s) not found using selectors: [CSS(body)]`, without the text, after 20 seconds
- **`chromiumoxide`** and **`headless_chrome`**: ``expected `document.body.innerText.includes("Welcome back, Taylor")` to be true, but it's false``, from our own helper

The full output is in `results/45665ab/broken/`.

## Capabilities

From each crate's docs and source. "Partial" means the pieces are there, but the test has to put them together.

| | Laravel | `playwright-rs` | `chromiumoxide` | `viewpoint-test` | `thirtyfour` | `headless_chrome` |
| --- | --- | --- | --- | --- | --- | --- |
| Waits by itself | Yes | Yes | No | Yes | Partial: elements only | Partial: elements only |
| Text assertions | Yes | Yes | No | Yes | Partial: a query by text | No |
| Finds by label or name, without CSS | Yes | Yes | No | Yes | Partial: name, not label | No |
| Dialogs | Yes | Yes | Partial: raw protocol | Yes | Yes | Yes |
| Iframes | Partial: same origin, one level | Yes | Partial: scripts only | Yes | Yes | No |
| Several tabs | Yes | Yes | Partial | Yes | Yes | Partial |
| File upload | Yes | Yes | Partial: raw protocol | Yes | Yes | Yes |
| Signs in without the form | Yes | Partial: cookies or saved state | Partial: cookies | Partial: cookies or saved state | Partial: cookies | Partial: cookies |
| Shares the test's database transaction | Yes | Partial: can serve a Rust app from the test | No | No | No | No |
| Screenshot on failure | Yes | No | No | No | Partial: a collector you call | No |
| Browsers other than Chrome | No | Yes | No | No | Yes | No |

## Notes on the other tools

- **`viewpoint-test`**: its assertions check every 100 ms, which explains part of its slow step. `fill` clears a field with Control+A, which selects nothing on macOS, so `support.rs` clears it first.
- **`thirtyfour`**: it starts a browser for each test. The docs of `ElementQuery::ignore_errors` say that a query ignores errors by default, but the code doesn't, which lets `stale element reference` through. The suite keeps the default.
- **`headless_chrome`**: its reader thread parks for 100 ms after each quiet read, so nearly every call takes 100 ms. The suite types with one call per field, because `type_into` makes two per character.

## How it was measured

- An Amp orb: Intel Xeon at 2.60 GHz, 8 CPUs, 16 GB, Debian 13, with nothing else running.
- Chrome headless shell 159.0.8154.112 for every tool, `agent-browser` 0.45.1, and rustc 1.100.1, with `--release`.
- `playwright-rs` 0.22.0, `chromiumoxide` 0.9.1, `viewpoint-test` 0.4.3, `thirtyfour` 0.38.3, and `headless_chrome` 1.0.22.
- The command was `python3 bench.py all 1`.
- Memory is the peak proportional set size of the test process, the browsers, and the servers. It leaves out one small Chrome helper that runs as root.

Not measured: other browsers, a headed browser, CI machines, and macOS with the current `bench.py`, whose process cleanup is untested there.

## Layout

- `scenarios.txt`: the 100 scenarios (40 short, 40 medium, 20 long), as a plain list.
- `generate.py`: checks the list and writes `tests/browser/{short,medium,long}.rs` for every tool. Edit the list or the generator, never those files.
- `app/`: the Laravel app, and our suite in `app/tests/browser`.
- `suites/<tool>/`: one crate per tool. `tests/browser/support.rs` is written by hand and holds what the tool lacks.
- `suites/common/server.rs`: starts the app for the other tools, one server with its own in-memory database per test.
- `tests/browser/probes.rs`, in each suite: the startup, 200 steps on one page, and one broken assertion.
- `bench.py`: fetches the framework into `framework/`, which Git ignores, and runs the measurements.
