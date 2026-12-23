"""Summarize bench.sh's raw.csv, per-test.csv and memory.csv as Markdown medians."""

import csv
import os
import platform
import re
import statistics
import subprocess
import sys

out = sys.argv[1]
raw = list(csv.DictReader(open(f"{out}/raw.csv")))
per_test = list(csv.DictReader(open(f"{out}/per-test.csv")))
memory = list(csv.DictReader(open(f"{out}/memory.csv")))

SIDES = {
    "rust-native": "Rust, new driver",
    "rust-agent": "Rust, agent-browser",
    "php": "Pest (Playwright)",
    "dusk": "Dusk (ChromeDriver)",
}
HEADER = " | ".join(SIDES.values()) + " |\n" + "| --- " * (len(SIDES) + 1) + "|"
CONFIGS = {
    "serial": "Serial, 1 worker",
    "default": "Defaults",
    "workers-4": "4 workers",
    "workers-8": "8 workers",
    "cold": "Cold start, 1 test",
    "startup": "Startup, no tests",
}
EXPECTED = {"startup": 0, "cold": 1}


def values(rows, config, side, value):
    return [value(r) for r in rows if r["config"] == config and r["side"] == side]


def seconds(row):
    return float(row["seconds"])


def cpu(row):
    # Until the command exits, plus what browsers and daemons use in the second after it.
    return float(row["cpu"]) + float(row["left_cpu"])


def mib(row):
    return float(row["mib"])


METRICS = [
    *[(f"{label}: time", raw, config, seconds, "{:.3f} s" if config in EXPECTED else "{:.2f} s") for config, label in CONFIGS.items()],
    *[(f"{CONFIGS[config]}: CPU time", raw, config, cpu, "{:.1f} s") for config in ("serial", "workers-8")],
    *[(f"{CONFIGS[config]}: peak memory", memory, config, mib, "{:.0f} MiB") for config in ("serial", "workers-8")],
]


def table(cell):
    print(f"| | {HEADER}")
    for label, rows, config, value, unit in METRICS:
        if value in (cpu, mib) and not memory:
            continue  # Without cgroups, neither is measured.
        cells = [values(rows, config, side, value) for side in SIDES]
        print(f"| {label} | " + " | ".join(cell(c, unit) if c else "n/a" for c in cells) + " |")


def spread(numbers, unit):
    percent = (max(numbers) - min(numbers)) / statistics.median(numbers) * 100
    return f"{unit.format(min(numbers))} to {unit.format(max(numbers))} ({percent:.0f}%)"


def version(command):
    output = subprocess.run(command, shell=True, capture_output=True, text=True).stdout
    return re.sub(r"\x1b\[[0-9;]*m", "", output).strip().removesuffix(".")


runs = len({r["run"] for r in raw if r["config"] == "serial"})
print(f"# Browser testing benchmark\n\nMedian of {runs} runs, 60 tests per suite. Dusk runs only serially.\n")
table(lambda numbers, unit: unit.format(statistics.median(numbers)))

print("\n## Median time per test, serial run, inside the process\n")
print(f"| Scenario | {HEADER}")
for scenario in ["overhead", "form", "navigation", "delayed", "isolation"]:
    cells = []
    for side in SIDES:
        times = [
            float(r["seconds"]) * 1000
            for r in per_test
            if r["side"] == side and re.match(r"(?:b\d+::|test_)?([a-z]+)", r["test"]).group(1) == scenario
        ]
        cells.append(f"{statistics.median(times):.0f} ms" if times else "n/a")
    print(f"| {scenario} | " + " | ".join(cells) + " |")

print("\n## Lowest to highest run, and that range as a share of the median\n")
table(spread)

print("\n## Tests passed\n")
tested = [("", r) for r in raw if not r["config"].startswith("build")] + [("memory ", r) for r in memory]
short = [(kind, r) for kind, r in tested if int(r["passed"]) != EXPECTED.get(r["config"], 60) or int(r["failed"])]
print(f"{len(tested) - len(short)} of {len(tested)} runs passed every test.")
for kind, r in short:
    print(f"- {kind}{r['config']}, {SIDES[r['side']]}, run {r['run']}: {r['passed']} passed, {r['failed']} failed")

print("\n## Rust compile time (not in the suite times above)\n")
for config, label in [
    ("build-clean", "Clean build"),
    ("build-incremental", "Rebuild after editing a test"),
    ("build-noop", "`cargo test` with nothing to build"),
]:
    times = [values(raw, config, side, seconds) for side in ("rust-native", "rust-agent")]
    if all(times):
        print(f"- {label}: {times[0][0]:.2f} s with the new driver, {times[1][0]:.2f} s with agent-browser")

root = f"{out}/.."
is_mac = platform.system() == "Darwin"
playwright = "~/Library/Caches/ms-playwright" if is_mac else "~/.cache/ms-playwright"
driver = ("mac-arm" if platform.machine() == "arm64" else "mac-intel") if is_mac else "linux"
shell = "chrome-headless-shell --version | grep -oE '[0-9.]{5,}'"
revision = "grep -oE 'rev = \"[0-9a-f]+' {}/Cargo.toml | cut -d'\"' -f2"
print("\n## Versions\n")
# Kept out of the f-strings below: before Python 3.12, those can't hold a backslash.
php = version("php -r 'echo PHP_VERSION;'")
chromedriver = version(f"{root}/dusk-app/vendor/laravel/dusk/bin/chromedriver-{driver} --version | cut -d' ' -f2")
print(f"- Rust, new driver: rust-framework {version(revision.format(f'{root}/rust-app-native'))}")
print(f"- Rust, agent-browser: rust-framework {version(revision.format(f'{root}/rust-app-agent'))}, {version('agent-browser --version')}")
print(f"- Chrome headless shell for both and Dusk: {version(f'~/.agent-browser/browsers/chrome-headless-shell/*/*/{shell}')}")
print(f"- {version(f'cd {root}/php-app && ./vendor/bin/pest --version')}, Playwright {version(f'node {root}/php-app/node_modules/playwright/cli.js --version').replace('Version ', '')}, its Chromium headless shell {version(f'{playwright}/chromium_headless_shell-*/*/{shell}')}")
print(f"- Laravel Dusk {version(f'cd {root}/dusk-app && composer show laravel/dusk | grep versions').split()[-1]}, ChromeDriver {chromedriver}")
print(f"- PHP {php}, {version(f'cd {root}/php-app && php artisan --version')}, Node {version('node --version')}")
print(f"- {version('rustc --version')}")
print(f"- {os.cpu_count()} cores, {version('uname -sr')}")
