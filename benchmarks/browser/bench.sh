#!/usr/bin/env bash
# Benchmarks four browser testing tools with the same 60 tests, 5 scenarios x 10 batches with overhead
# twice per batch: Laravel for Rust's new driver (rust-app-native) and its agent-browser driver
# (rust-app-agent), Pest's browser plugin (php-app), and Laravel Dusk (dusk-app), which runs serially.
#
#   ./bench.sh                 # 5 runs of each configuration
#   RUNS=3 ./bench.sh          # fewer runs
#   CLEAN_BUILD=1 ./bench.sh   # also time a clean build of both Rust apps
#
# Writes results/raw.csv, results/per-test.csv, results/memory.csv and results/summary.md.
set -euo pipefail

source "$(cd "$(dirname "$0")" && pwd)/lib.sh"
runs="${RUNS:-5}"
out="$here/results"
mkdir -p "$out"
raw="$out/raw.csv"
per_test="$out/per-test.csv"
memory="$out/memory.csv"
echo "config,side,run,position,seconds,cpu,left,left_cpu,passed,failed" > "$raw"
echo "side,run,test,seconds" > "$per_test"
echo "config,side,run,position,mib,processes,samples,seconds,passed,failed,by_program" > "$memory"

# Build the Rust tests first, timing an incremental rebuild (and a clean one when asked).
build() {
    local config="$1" side="$2" start=$EPOCHREALTIME
    (cd "${apps[$side]}" && cargo test -q --test browser --no-run 2>/dev/null)
    echo "$config,$side,1,,$(bc <<< "$EPOCHREALTIME - $start"),,,,," >> "$raw"
}
declare -A bins
for side in rust-native rust-agent; do
    if [[ "${CLEAN_BUILD:-0}" == 1 ]]; then
        (cd "${apps[$side]}" && cargo clean -q)
        build build-clean "$side"
    fi
    bins[$side]="$(rust_bin "$side")"
    touch "${apps[$side]}/tests/browser.rs"
    build build-incremental "$side"
    build build-noop "$side"
done

# The Rust apps have 50 batches; these filters pick the 10 that the PHP apps have.
rust60=(b01:: b02:: b03:: b04:: b05:: b06:: b07:: b08:: b09:: b10::)

# Set `command` to what SIDE runs for CONFIG, or fail when the side has no such configuration.
command_for() {
    local config="$1" side="$2" junit="$3" bin="${bins[$2]:-}" pest=./vendor/bin/pest
    case "$config/$side" in
        # Startup without a browser: PHP's boot, against the Rust test binary.
        startup/rust-*) command=("$bin" no-such-test) ;;
        startup/php) command=("$pest" --filter=no-such-test) ;;
        startup/dusk) command=(php artisan dusk --filter=no-such-test) ;;

        # Cold start: the whole process for one visit plus one assertion, browser launch included.
        cold/rust-*) command=(env BROWSER_MAX_SESSIONS=1 "$bin" b01::overhead_a --exact) ;;
        cold/php) command=("$pest" --filter="overhead 01a") ;;
        cold/dusk) command=(php artisan dusk --filter='test_overhead_01a$') ;;

        # One worker, with each test's time.
        serial/rust-*) command=(env RUSTC_BOOTSTRAP=1 BROWSER_MAX_SESSIONS=1 "$bin" "${rust60[@]}"
            -Z unstable-options --format json --report-time --test-threads=1) ;;
        serial/php) command=("$pest" --log-junit "$junit") ;;
        serial/dusk) command=(php artisan dusk --log-junit "$junit") ;;

        # Each tool's default: Pest uses one process per core, Rust one browser per core, at most 8.
        default/rust-*) command=("$bin" "${rust60[@]}") ;;
        default/php) command=("$pest" --parallel) ;;

        # The same number of workers on each side.
        workers-*/rust-*) command=(env BROWSER_MAX_SESSIONS="${config#*-}" "$bin" "${rust60[@]}" --test-threads="${config#*-}") ;;
        workers-*/php) command=("$pest" --parallel --processes="${config#*-}") ;;
        *) return 1 ;;
    esac
}

per_test_times() {
    python3 - "$@" >> "$per_test" <<'EOF'
import json, sys, xml.etree.ElementTree as ET
side, n, log, junit = sys.argv[1:]
if side.startswith("rust"):
    for line in open(log):
        if line.startswith("{") and '"exec_time"' in line:
            event = json.loads(line)
            if event.get("type") == "test":
                print(f"{side},{n},{event['name']},{event['exec_time']}")
else:
    for case in ET.parse(junit).iter("testcase"):
        print(f"{side},{n},{case.get('name')},{case.get('time')}")
EOF
}

# run CONFIG ROUND: time CONFIG on every side that has it, in the round's order.
run() {
    local config="$1" n="$2" position=0 side log junit
    for side in $(order "$n"); do
        log="/tmp/bench-$config-$side-$n.log" junit="/tmp/bench-junit-$side-$n.xml"
        command_for "$config" "$side" "$junit" || continue
        position=$((position + 1))
        rm -f "$junit"
        measure "$side" "$log" "" -- "${command[@]}"
        echo "$config,$side,$n,$position,$seconds,$cpu,$left,$left_cpu,$passed,$failed" >> "$raw"
        echo "  $config $side run $n: ${seconds:0:6} s, ${cpu:-unknown} s CPU, $passed passed, $failed failed"
        if [[ "$config" == serial ]]; then per_test_times "$side" "$n" "$log" "$junit"; fi
    done
}

# run_memory CONFIG ROUND: the same, sampling memory. Its times aren't comparable to the others.
run_memory() {
    local config="$1" n="$2" position=0 side log peak=/tmp/bench-memory.json
    for side in $(order "$n"); do
        log="/tmp/bench-memory-$config-$side-$n.log"
        command_for "$config" "$side" "/tmp/bench-junit-memory.xml" || continue
        position=$((position + 1))
        measure "$side" "$log" "$peak" -- "${command[@]}"
        jq -r --arg row "$config,$side,$n,$position" --arg end "$seconds,$passed,$failed" \
            '"\($row),\(.mib),\(.processes),\(.samples),\($end),\"\(.by_program | to_entries | map("\(.key)=\(.value)") | join(" "))\""' \
            "$peak" >> "$memory"
        echo "  memory $config $side run $n: $(jq -r '"\(.mib) MiB in \(.processes) processes, \(.samples) samples"' "$peak"), $passed passed, $failed failed"
    done
}

enter_cgroups

# The first run ever on a machine reads browsers and packages from disk, so each side runs once before
# the timed rounds. These runs are in raw.csv as `warmup`, and in no median.
for side in "${sides[@]}"; do
    command_for default "$side" "" || command_for serial "$side" /tmp/bench-junit-warmup.xml
    measure "$side" "/tmp/bench-warmup-$side.log" "" -- "${command[@]}"
    echo "warmup,$side,1,,$seconds,$cpu,$left,$left_cpu,$passed,$failed" >> "$raw"
    echo "  warmup $side: ${seconds:0:6} s, $passed passed, $failed failed"
    if [[ "$passed" == 0 ]]; then
        tail -40 "/tmp/bench-warmup-$side.log" >&2
        echo "$side can't run its tests here." >&2
        exit 1
    fi
done

for n in $(seq 1 "$runs"); do
    echo "Run $n of $runs"
    for config in startup cold serial default workers-4 workers-8; do run "$config" "$n"; done
done
for n in $(seq 1 "$runs"); do
    has_cgroups || break
    echo "Memory run $n of $runs"
    for config in serial workers-8; do run_memory "$config" "$n"; done
done

python3 "$here/summarize.py" "$out" | tee "$out/summary.md"
