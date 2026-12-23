#!/usr/bin/env bash
# Times each tool's default mode on 60, 120 and 300 tests: Dusk serially, Pest with --parallel,
# and Rust with its default browsers. RUNS=3 ./scale.sh; writes results/scale.csv and prints medians.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"

for path in php-app/vendor/bin/pest php-app/node_modules/.bin/playwright php-app/.env dusk-app/vendor/autoload.php dusk-app/.env; do
    [[ -e "$here/$path" ]] || { echo "$path is missing. Run ./setup.sh first." >&2; exit 1; }
done
runs="${RUNS:-3}"
out="$here/results/scale.csv"
echo "tests,side,run,seconds,passed" > "$out"

cd "$here/rust-app"
cargo test -q --test browser --no-run 2>/dev/null
rust_bin="$(cargo test --test browser --no-run --message-format=json 2>/dev/null \
    | jq -r 'select(.executable != null and .target.name == "browser") | .executable')"

(cd "$here/dusk-app" && exec php artisan serve --host=127.0.0.1 --port=8000 > /tmp/scale-serve.log 2>&1) &
cleanup() {
    for pid in $(pgrep -f "php artisan serve"); do kill "$pid" 2>/dev/null || true; done
    "$here/batches.sh" 60
}
trap cleanup EXIT
sleep 2

stop_daemons() {
    # Linux cuts the process name to agent-browser-l; macOS gives all of agent-browser-darwin-arm64.
    pkill -x 'agent-browser-(l|darwin).*' 2>/dev/null || true
    pkill -f "playwright/cli.js run-server" 2>/dev/null || true
    pkill -x chromedriver 2>/dev/null || true
    sleep 1
}

for tests in 60 120 300; do
    "$here/batches.sh" "$tests"
    filters=()
    for i in $(seq -w 1 $((tests / 6)) | sed 's/^\(.\)$/0\1/'); do filters+=("b$i::"); done

    for n in $(seq 1 "$runs"); do
        for side in dusk php rust; do
            stop_daemons
            log="/tmp/scale-$tests-$side-$n.log"
            start=$(date +%s.%N)
            case "$side" in
                dusk) (cd "$here/dusk-app" && php artisan dusk) > "$log" 2>&1 || true ;;
                php) (cd "$here/php-app" && ./vendor/bin/pest --parallel) > "$log" 2>&1 || true ;;
                rust) "$rust_bin" "${filters[@]}" > "$log" 2>&1 || true ;;
            esac
            end=$(date +%s.%N)
            passed=$(grep -oE '"passed":[0-9]+|ok\. [0-9]+ passed' "$log" | grep -oE '[0-9]+' | head -1 || true)
            seconds=$(echo "$end - $start" | bc)
            echo "$tests,$side,$n,$seconds,${passed:-0}" >> "$out"
            echo "  $tests tests, $side run $n: $(echo "$seconds" | cut -c1-6) s, ${passed:-0} passed"
        done
    done
done
stop_daemons

python3 - "$out" <<'EOF'
import csv, statistics, sys
rows = list(csv.DictReader(open(sys.argv[1])))
print("\n| Tests | Dusk (serial) | Pest (--parallel) | Rust (default) |")
print("| --- | --- | --- | --- |")
for tests in ("60", "120", "300"):
    cells = []
    for side in ("dusk", "php", "rust"):
        times = [float(r["seconds"]) for r in rows if r["tests"] == tests and r["side"] == side]
        passed = sorted({r["passed"] for r in rows if r["tests"] == tests and r["side"] == side})
        cells.append(f"{statistics.median(times):.2f} s ({'/'.join(passed)} passed)")
    print(f"| {tests} | " + " | ".join(cells) + " |")
EOF
