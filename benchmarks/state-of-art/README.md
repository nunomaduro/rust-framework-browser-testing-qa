# State of the art

Compares Laravel for Rust's browser testing API with `playwright-rs`, `chromiumoxide`, `viewpoint-test`, `thirtyfour`, and `headless_chrome`, on the same 100 tests of the same app.

**Status: unfinished. The suites are written, but nothing has been measured yet.** The numbers under "What the first runs showed" come from a busy machine. Don't publish them.

## Layout

- `scenarios.txt`: the 100 scenarios (40 short, 40 medium, 20 long), as a plain list.
- `generate.py`: checks the list and writes `tests/browser/{short,medium,long}.rs` for every tool. Edit the list or the generator, never those files.
- `app/`: the Laravel app, and our suite in `app/tests/browser`.
- `suites/<tool>/`: one crate per tool. `tests/browser/support.rs` is written by hand and holds what the tool lacks; count it apart from the tests.
- `suites/common/server.rs`: starts the app for the other tools, one server with its own in-memory database per test.
- `tests/browser/probes.rs`, in each suite: the startup, 200 steps on one page, and one broken assertion.
- `bench.py`: runs the measurements. Run it without arguments for its commands.

## Set up

The framework checkout changes while people work on it, so the app builds against a snapshot of one commit. Git ignores the snapshot. From this directory:

```sh
mkdir -p framework
git -C ../../../../laravel/omega/browser-testing archive a598b21b | tar -x -C framework
python3 generate.py
(cd app && cargo build --release --bin server)
python3 bench.py broken
```

The other tools need the `server` binary. `bench.py` passes every tool the Chrome headless shell 159.0.8154.112 that `agent-browser` installed.

## What is left

1. Build the app against the snapshot. That build was interrupted, so it has never finished.
2. Run every suite once. No suite has run since the last scenario change, a `count "#plan-error" 0` step in `signing_up_with_every_mistake`.
3. Check that `bench.py` finds what a run leaves behind. It marks its processes with the variable `STATE_OF_ART` and looks for it with `ps -E`. This is new and untested, and `ps` didn't show the variable for `/bin/sleep`. Never go back to matching processes by name: that can kill the browsers of other sessions, and may have done so once.
4. Wait for a quiet machine, then run `compile`, `suites 5`, `probes 5`, and `memory 3`, one at a time. `headless_chrome` takes most of the time.
5. Run `broken`, and paste one real failure message per tool.
6. Count the lines of test and support code per tool, list the setup steps, and fill in the capability table from each crate's source.
7. Replace this README with the report.

## The brief

- Report four tables with one column per tool: speed, reliability, authoring, and capabilities.
- Speed: the 100 tests at 1 and 8 workers, the median time of a short, medium, and long test, process start to first step, the cost of a step (200 `fill` and assert steps on one page), and peak memory of the browsers and the test process.
- Reliability: failures across all runs. Flaky tests are results, so don't retry them away.
- Authoring: lines of test code, lines of support code, setup steps for a new developer, and what the same broken assertion prints.
- Capabilities (yes, no, or partial): auto-waiting, text assertions, selecting by label or name without CSS, dialogs, iframes, multiple tabs, file upload, signing in without the form, sharing the test's database transaction with the server, a screenshot on failure, and browsers other than Chrome.
- Also report the machine, OS, Chrome, and crate versions, the exact commands, and a short verdict: where ours is faster or slower and by how much, where the time goes, and what wasn't measured.
- Fairness: same machine and Chrome, headless, nothing else running, `--release`, compile time apart from run time, and at least 5 runs, with the median, minimum, maximum, and count. Use each tool as its docs recommend, never with fixed sleeps. If a crate can't be made to work, say so with its error.
- Don't edit, commit, or push anything in the framework checkout. Report bugs in our API; don't fix them.

## What the first runs showed

One run per suite at 8 workers, before the last scenario change, while another session was running browser tests:

| Tool | Passed | Seconds |
| --- | --- | --- |
| Laravel | 100 | 6.5 |
| `playwright-rs` | 100 | 4.5 |
| `chromiumoxide` | 99 | 3.0 |
| `thirtyfour` | 95 | 9.1 |
| `viewpoint-test` | 93 | 36.6 |
| `headless_chrome` | 100 | 56.4 |

One noisy round of the probes:

| Tool | Start to first step, ms | One step, ms |
| --- | --- | --- |
| Laravel | 819 | 34.3 |
| `playwright-rs` | 1094 | 1.8 |
| `chromiumoxide` | 411 | 16.7 |
| `viewpoint-test` | 374 | 76.4 |
| `thirtyfour` | 1013 | 13.7 |
| `headless_chrome` | 931 | 614 |

Laravel's step probe awaited each pair of steps then. It now awaits one chain, and hasn't run since.

## Findings to report

- **Laravel**: driver commands go through the `agent-browser` CLI, one process each. That is the likely reason a step costs more than Playwright's, but it hasn't been profiled.
- **`chromiumoxide`**: its one failure was a race in the scenario, which the `#plan-error` step should fix.
- **`viewpoint-test`**: `fill` clears a field with Control+A, which selects nothing on macOS, so it adds to the text that's there. `support.rs` clears the field first. At 8 workers, 7 tests failed with `wait error: timeout after 30s`; at 1 worker, all 100 passed.
- **`thirtyfour`**: the docs of `ElementQuery::ignore_errors` say that a query ignores errors by default, but the code doesn't. Text checks during a navigation can fail with `stale element reference`. The suite keeps the default.
- **`headless_chrome`**: its reader thread parks for 100 ms after each quiet read, so nearly every call takes 100 ms. The suite types with `send_character`, one call per field, because `type_into` makes two calls per character.
