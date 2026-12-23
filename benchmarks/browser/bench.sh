#!/usr/bin/env bash
# Benchmarks Pest's browser plugin (php-app) against Laravel for Rust's browser testing (rust-app)
# with the same 60 tests: 5 scenarios x 10 batches, overhead twice per batch.
#
#   ./bench.sh                 # 5 runs of each configuration
#   RUNS=3 ./bench.sh          # fewer runs
#   CLEAN_BUILD=1 ./bench.sh   # also time a clean Rust build (about a minute)
#
# Writes results/raw.csv, results/per-test.csv and results/summary.md.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"

for path in php-app/vendor/bin/pest php-app/node_modules/.bin/playwright php-app/.env dusk-app/vendor/autoload.php dusk-app/.env; do
    [[ -e "$here/$path" ]] || { echo "$path is missing. Run ./setup.sh first." >&2; exit 1; }
done
runs="${RUNS:-5}"
out="$here/results"
mkdir -p "$out"
raw="$out/raw.csv"
per_test="$out/per-test.csv"
echo "config,side,run,seconds,passed" > "$raw"
echo "side,run,test,seconds" > "$per_test"

php_app="$here/php-app"
dusk_app="$here/dusk-app"
rust_app="$here/rust-app"

# The Rust side leaves each slot's agent-browser daemon and Chrome running until they've idled
# two minutes. Stop them after every run, so runs don't compete with leftovers for the CPU.
stop_daemons() {
    # Linux cuts the process name to agent-browser-l; macOS gives all of agent-browser-darwin-arm64.
    pkill -x 'agent-browser-(l|darwin).*' 2>/dev/null || true
    pkill -f "playwright/cli.js run-server" 2>/dev/null || true
    pkill -x chromedriver 2>/dev/null || true
    sleep 1
}

now() { date +%s.%N; }

# Build the Rust tests first, timing an incremental rebuild (and a clean one when asked).
cd "$rust_app"
if [[ "${CLEAN_BUILD:-0}" == 1 ]]; then
    cargo clean -q
    start=$(now); cargo test -q --test browser --no-run 2>/dev/null; end=$(now)
    echo "build,rust-clean,1,$(echo "$end - $start" | bc),1" >> "$raw"
fi
cargo test -q --test browser --no-run 2>/dev/null
touch tests/browser.rs
start=$(now); cargo test -q --test browser --no-run 2>/dev/null; end=$(now)
echo "build,rust-incremental,1,$(echo "$end - $start" | bc),1" >> "$raw"
rust_bin="$(cargo test --test browser --no-run --message-format=json 2>/dev/null \
    | jq -r 'select(.executable != null and .target.name == "browser") | .executable')"
start=$(now); cargo test -q --test browser --no-run 2>/dev/null; end=$(now)
echo "build,cargo-noop,1,$(echo "$end - $start" | bc),1" >> "$raw"

# run CONFIG SIDE RUN -- COMMAND...: time COMMAND in its app and record how many tests passed.
run() {
    local config="$1" side="$2" n="$3"; shift 4
    local dir="$php_app" log="/tmp/bench-$config-$side-$n.log"
    [[ "$side" == rust ]] && dir="$rust_app"
    [[ "$side" == dusk ]] && dir="$dusk_app"
    stop_daemons
    cd "$dir"
    local start end passed
    start=$(now)
    "$@" > "$log" 2>&1 || true
    end=$(now)
    if [[ "$side" != rust ]]; then
        passed=$(grep -o '"passed":[0-9]*' "$log" | head -1 | cut -d: -f2 || true)
    else
        passed=$(grep -oE 'ok\. [0-9]+ passed|"passed": [0-9]+' "$log" | grep -oE '[0-9]+' | head -1 || true)
    fi
    echo "$config,$side,$n,$(echo "$end - $start" | bc),${passed:-0}" >> "$raw"
    echo "  $config $side run $n: $(echo "$end - $start" | bc | cut -c1-6) s, ${passed:-0} passed"
}

pest="./vendor/bin/pest"
# The Rust app has 50 batches; these filters pick the 10 that the PHP apps have.
rust60=(b01:: b02:: b03:: b04:: b05:: b06:: b07:: b08:: b09:: b10::)
# Dusk drives the app that `php artisan serve` serves, which runs for the whole benchmark.
(cd "$dusk_app" && exec php artisan serve --host=127.0.0.1 --port=8000 > /tmp/bench-dusk-serve.log 2>&1) &
trap 'pkill -f "127.0.0.1:8000" 2>/dev/null || true' EXIT
sleep 2
for n in $(seq 1 "$runs"); do
    echo "Run $n of $runs"

    # Startup without a browser: PHP and Pest boot, against the Rust test binary.
    run startup php "$n" -- $pest --filter=no-such-test
    run startup rust "$n" -- "$rust_bin" no-such-test

    # Cold start: the whole process for one visit plus one assertion, browser launch included.
    run cold php "$n" -- $pest --filter="overhead 01a"
    run cold rust "$n" -- env BROWSER_MAX_SESSIONS=1 "$rust_bin" b01::overhead_a --exact
    run cold dusk "$n" -- php artisan dusk --filter='test_overhead_01a$'

    # One worker, with each test's time.
    run serial php "$n" -- $pest --log-junit "/tmp/bench-junit-$n.xml"
    run serial rust "$n" -- env RUSTC_BOOTSTRAP=1 BROWSER_MAX_SESSIONS=1 "$rust_bin" "${rust60[@]}" \
        -Z unstable-options --format json --report-time --test-threads=1
    # Dusk runs only serially here.
    run serial dusk "$n" -- php artisan dusk --log-junit "/tmp/bench-dusk-junit-$n.xml"
    python3 - "$n" "/tmp/bench-junit-$n.xml" "/tmp/bench-serial-rust-$n.log" "/tmp/bench-dusk-junit-$n.xml" >> "$per_test" <<'EOF'
import json, sys, xml.etree.ElementTree as ET
n, junit, rust, dusk = sys.argv[1:]
for side, path in [("php", junit), ("dusk", dusk)]:
    for case in ET.parse(path).iter("testcase"):
        print(f"{side},{n},{case.get('name')},{case.get('time')}")
for line in open(rust):
    line = line.strip()
    if line.startswith("{") and '"exec_time"' in line:
        event = json.loads(line)
        if event.get("type") == "test":
            print(f"rust,{n},{event['name']},{event['exec_time']}")
EOF

    # Each tool's default parallelism: Pest uses one process per core, Rust one browser per core, at most 8.
    run default php "$n" -- $pest --parallel
    run default rust "$n" -- "$rust_bin" "${rust60[@]}"

    # The same number of workers on both sides.
    run workers-4 php "$n" -- $pest --parallel --processes=4
    run workers-4 rust "$n" -- env BROWSER_MAX_SESSIONS=4 "$rust_bin" "${rust60[@]}" --test-threads=4
    run workers-8 php "$n" -- $pest --parallel --processes=8
    run workers-8 rust "$n" -- env BROWSER_MAX_SESSIONS=8 "$rust_bin" "${rust60[@]}" --test-threads=8

done
stop_daemons

python3 "$here/summarize.py" "$out" | tee "$out/summary.md"
