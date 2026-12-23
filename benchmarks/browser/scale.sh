#!/usr/bin/env bash
# Times each tool's default mode on 60, 120 and 300 tests: Dusk serially, Pest with --parallel,
# and both Rust drivers with their default browsers. RUNS=3 ./scale.sh; writes results/scale.csv and
# prints medians.
set -euo pipefail

source "$(cd "$(dirname "$0")" && pwd)/lib.sh"
runs="${RUNS:-3}"
out="$here/results/scale.csv"
echo "tests,side,run,position,seconds,cpu,left,left_cpu,passed,failed" > "$out"

declare -A bins
for side in rust-native rust-agent; do bins[$side]="$(rust_bin "$side")"; done

enter_cgroups
trap 'stop_leftovers; "$here/batches.sh" 60' EXIT

# Read every browser and package from disk once before timing: see bench.sh.
"$here/batches.sh" 60
for side in "${sides[@]}"; do
    case "$side" in
        rust-*) command=("${bins[$side]}" b01::) ;;
        php) command=(./vendor/bin/pest --filter=Batch01) ;;
        dusk) command=(php artisan dusk --filter=Batch01) ;;
    esac
    measure "$side" "/tmp/scale-warmup-$side.log" "" -- "${command[@]}"
done

for tests in 60 120 300; do
    "$here/batches.sh" "$tests"
    filters=()
    for i in $(seq -w 1 $((tests / 6)) | sed 's/^\(.\)$/0\1/'); do filters+=("b$i::"); done

    for n in $(seq 1 "$runs"); do
        position=0
        for side in $(order "$n"); do
            position=$((position + 1))
            case "$side" in
                rust-*) command=("${bins[$side]}" "${filters[@]}") ;;
                php) command=(./vendor/bin/pest --parallel) ;;
                dusk) command=(php artisan dusk) ;;
            esac
            measure "$side" "/tmp/scale-$tests-$side-$n.log" "" -- "${command[@]}"
            echo "$tests,$side,$n,$position,$seconds,$cpu,$left,$left_cpu,$passed,$failed" >> "$out"
            echo "  $tests tests, $side run $n: ${seconds:0:6} s, ${cpu:-unknown} s CPU, $passed passed, $failed failed"
        done
    done
done

python3 - "$out" <<'EOF'
import csv, statistics, sys
rows = list(csv.DictReader(open(sys.argv[1])))
print("\n| Tests | Rust, new driver | Rust, agent-browser | Pest (--parallel) | Dusk (serial) |")
print("| --- | --- | --- | --- | --- |")
for tests in ("60", "120", "300"):
    cells = []
    for side in ("rust-native", "rust-agent", "php", "dusk"):
        mine = [r for r in rows if r["tests"] == tests and r["side"] == side]
        times = [float(r["seconds"]) for r in mine]
        passed = "/".join(r["passed"] for r in mine)
        cells.append(f"{statistics.median(times):.2f} s ({min(times):.2f} to {max(times):.2f}; {passed} passed)")
    print(f"| {tests} | " + " | ".join(cells) + " |")
EOF
