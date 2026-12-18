# Laravel for Rust QA

Real applications, end-to-end scenarios, and benchmarks for [Laravel for Rust](https://github.com/nunomaduro/rust-framework). They check that the framework's features work together as users use them, catch regressions before a release, and keep comparisons with other tools reproducible.

A bug this repository finds gets its regression test in the framework itself. This repository holds scenarios and numbers, not a second copy of the framework's tests.

## Layout

| Path | What it holds |
| --- | --- |
| `apps/` | Laravel for Rust applications, each with its own browser test suite. |
| `benchmarks/browser/` | The same 60 browser tests in Laravel Dusk, Pest with Playwright, and Laravel for Rust, and the scripts that time them. See its [README](benchmarks/browser/README.md). |

Each Rust application pins the framework to a commit in its `Cargo.toml`. Bump the `rev` there to test a newer commit.

## Running

Browser tests need `agent-browser` and Chrome headless shell:

```shell
npm i -g agent-browser@0.38.1 && agent-browser install --with-deps
npx --yes @puppeteer/browsers@3.3.3 install chrome-headless-shell@159.0.8154.112 --path ~/.agent-browser/browsers
```

Then run an application's browser tests from its directory with `cargo test --test browser`. For the benchmark, run `benchmarks/browser/setup.sh` once, then `benchmarks/browser/bench.sh` or `scale.sh`.

## CI

`.github/workflows/ci.yml` runs every Rust application's browser tests on each push and pull request, against the pinned commits. Every Monday it runs them against the latest commit of the framework's `browser-testing` branch, so a regression shows up within a week of reaching it.
