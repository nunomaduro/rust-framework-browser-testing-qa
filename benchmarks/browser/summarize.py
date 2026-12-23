"""Summarize bench.sh's results/raw.csv and results/per-test.csv as Markdown medians."""

import csv
import platform
import re
import statistics
import subprocess
import sys
from collections import defaultdict

out = sys.argv[1]
raw = list(csv.DictReader(open(f"{out}/raw.csv")))
per_test = list(csv.DictReader(open(f"{out}/per-test.csv")))


def median(config, side):
    times = [float(r["seconds"]) for r in raw if r["config"] == config and r["side"] == side]
    return statistics.median(times) if times else None


def passed(config, side):
    counts = {r["passed"] for r in raw if r["config"] == config and r["side"] == side}
    return "/".join(sorted(counts))


def fmt(value):
    return "n/a" if value is None else f"{value:.2f} s"


def version(command):
    try:
        output = subprocess.run(command, shell=True, capture_output=True, text=True).stdout
        return re.sub(r"\x1b\[[0-9;]*m", "", output).strip().removesuffix(".")
    except OSError:
        return "?"


driver = {"Linux": "linux", "Darwin": "mac-arm" if platform.machine() == "arm64" else "mac-intel"}[platform.system()]
runs = len({r["run"] for r in raw if r["config"] == "serial"})
print(f"# Browser testing benchmark\n\nMedian of {runs} runs, 60 tests per suite.\n")
print("| Configuration | Pest (Playwright) | Rust (agent-browser) | Dusk (ChromeDriver) | Passed (Pest / Rust / Dusk) |")
print("| --- | --- | --- | --- | --- |")
rows = [
    ("Serial, 1 worker", "serial", None),
    ("Defaults (Pest --parallel = 8 processes, Rust = 8 browsers)", "default", None),
    ("4 workers each", "workers-4", None),
    ("8 workers each", "workers-8", None),
    ("Cold start, 1 test", "cold", None),
    ("Startup, no tests", "startup", None),
]
for label, config, same in rows:
    print(
        f"| {label} | {fmt(median(config, 'php'))} | {fmt(median(config, 'rust'))} "
        f"| {fmt(median(config, 'dusk')) if median(config, 'dusk') is not None else ''} "
        f"| {passed(config, 'php')} / {passed(config, 'rust')} / {passed(config, 'dusk') or '-'} |"
    )

print("\n## Median time per test, serial run, inside the process\n")
print("| Scenario | Pest | Rust | Dusk |")
print("| --- | --- | --- | --- |")
by = defaultdict(list)
for r in per_test:
    scenario = re.match(r"(?:b\d+::|test_)?([a-z]+)", r["test"]).group(1)
    by[(scenario, r["side"])].append(float(r["seconds"]))
for scenario in ["overhead", "form", "navigation", "delayed", "isolation"]:
    cells = [by.get((scenario, side)) for side in ("php", "rust", "dusk")]
    print(f"| {scenario} | " + " | ".join(f"{statistics.median(c) * 1000:.0f} ms" if c else "n/a" for c in cells) + " |")

print("\n## Rust compile time (not in the suite times above)\n")
for side, label in [("rust-clean", "Clean build"), ("rust-incremental", "Rebuild after editing a test"), ("cargo-noop", "`cargo test` with nothing to build")]:
    value = median("build", side)
    if value is not None:
        print(f"- {label}: {value:.2f} s")

print("\n## Versions\n")
# Kept out of the f-strings below: before Python 3.12, those can't hold a backslash.
php = version("php -r 'echo PHP_VERSION;'")
chromedriver = version(f"{out}/../dusk-app/vendor/laravel/dusk/bin/chromedriver-{driver} --version | cut -d' ' -f2")
print(f"- PHP {php}, {version(f'cd {out}/../php-app && php artisan --version')}, Pest {version(f'cd {out}/../php-app && ./vendor/bin/pest --version')}")
print(f"- Playwright {version(f'{out}/../php-app/node_modules/.bin/playwright --version').replace('Version ', '')}, Chrome headless shell {version('ls ~/.cache/ms-playwright ~/Library/Caches/ms-playwright 2>/dev/null | grep headless | tail -1')}")
print(f"- {version('agent-browser --version')}, Chrome headless shell {version('ls ~/.agent-browser/browsers/chrome-headless-shell')}")
print(f"- Laravel Dusk {version(f'cd {out}/../dusk-app && composer show laravel/dusk | grep versions')}, ChromeDriver {chromedriver}, same Chrome headless shell as Rust")
print(f"- {version('rustc --version')}")
print(f"- {version('nproc')} cores")
