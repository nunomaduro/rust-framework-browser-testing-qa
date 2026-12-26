# Sourced by bench.sh and scale.sh: the three sides, the order they run in, and how a run is measured.
#
# Each run gets a cgroup of its own, which holds every process that the side starts, detached daemons
# and browsers included. Its CPU time comes from the kernel's counter, and stopping the cgroup leaves
# nothing for the next run to compete with. Needs cgroup v2, sudo and jq.
#
# macOS has no cgroups. There, only wall time is measured, and the browsers, drivers and servers that
# started during a run are found by name and stopped.

if ((BASH_VERSINFO[0] < 5)); then echo "This needs bash 5: brew install bash" >&2; exit 1; fi

# $EPOCHREALTIME uses the locale's decimal separator, and bc reads only a point.
unset LC_ALL
export LC_NUMERIC=C

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
sides=(rust php dusk)
declare -A apps=(
    [rust]="$here/rust-app"
    [php]="$here/php-app"
    [dusk]="$here/dusk-app"
)
for path in php-app/vendor/bin/pest php-app/node_modules/.bin/playwright \
    php-app/.env dusk-app/vendor/autoload.php dusk-app/.env; do
    [[ -e "$here/$path" ]] || { echo "$path is missing. Run ./setup.sh first." >&2; exit 1; }
done

cgroups=/sys/fs/cgroup/browser-bench
group="$cgroups/run"
has_cgroups() { [[ "$(uname)" == Linux ]]; }

# Rust and Dusk drive the same browser. Without this, Rust would pick the newest shell installed.
for shell in ~/.laravel/browsers/chrome-headless-shell/*-159.0.8154.112/*/chrome-headless-shell; do
    [[ -x "$shell" ]] || { echo "Chrome headless shell 159.0.8154.112 is missing. Run ./setup.sh first." >&2; exit 1; }
    export BROWSER_EXECUTABLE_PATH="$shell" DUSK_CHROME_BINARY="$shell"
done

# Move this script to a cgroup that the user owns, so starting a run in another one needs no sudo.
enter_cgroups() {
    has_cgroups || { trap stop_leftovers EXIT; return; }
    sudo mkdir -p "$cgroups/control"
    sudo chown -R "$(id -u):$(id -g)" "$cgroups"
    echo $$ | sudo tee "$cgroups/control/cgroup.procs" > /dev/null
    stop_leftovers
    trap stop_leftovers EXIT
}

# An interrupted run's processes, if any.
stop_leftovers() {
    if [[ -d "$group" || -n "${running_before+set}" ]]; then stop_run; fi
}

# Without cgroups, the processes that a run can leave behind.
tool_processes() { pgrep -f 'chrome-headless-shell|playwright/cli.js|chromedriver|artisan serve|127.0.0.1:8000' | sort || true; }
left_processes() {
    if has_cgroups; then cat "$group/cgroup.procs"; else comm -13 <(echo "$running_before") <(tool_processes); fi
}

# order ROUND: the sides in that round's order. Over three rounds, each side runs once in each
# position. Over six, it also runs twice straight after each other side.
order() {
    local rows=("0 1 2" "1 2 0" "2 0 1" "2 1 0" "0 2 1" "1 0 2") i
    for i in ${rows[$((($1 - 1) % 6))]}; do echo "${sides[$i]}"; done
}

rust_bin() {
    (cd "${apps[rust]}" && cargo test --test browser --no-run --message-format=json 2>/dev/null) \
        | jq -r 'select(.executable != null and .target.name == "browser") | .executable'
}

cpu_seconds() { has_cgroups || return 0; awk '$1 == "usage_usec" { printf "%.3f", $2 / 1000000 }' "$group/cpu.stat"; }

in_group() {
    if has_cgroups; then echo "$BASHPID" > "$group/cgroup.procs"; fi
    exec "$@"
}

# Stop what the run left behind: politely, so daemons remove their files, then by force.
stop_run() {
    local i
    if ! has_cgroups; then
        left_processes | xargs kill 2>/dev/null || true
        sleep 1
        left_processes | xargs kill -9 2>/dev/null || true
        unset running_before
        sleep 1
        return
    fi
    for i in $(seq 20); do
        grep -q 'populated 1' "$group/cgroup.events" || break
        if [[ "$i" == 1 ]]; then xargs -r kill < "$group/cgroup.procs" 2>/dev/null || true; fi
        sleep 0.1
    done
    echo 1 > "$group/cgroup.kill"
    while grep -q 'populated 1' "$group/cgroup.events"; do sleep 0.05; done
    rmdir "$group"
    sleep 1
}

# measure SIDE LOG MEMORY -- COMMAND: run COMMAND in the side's app, and set
#   seconds, cpu          wall and CPU time until COMMAND exits
#   left, left_cpu        processes still running a second later, and the CPU time they used in it
#   passed, failed        tests
# Without cgroups, cpu and left_cpu are empty.
# With a MEMORY file, also sample the run's memory into it, which slows the run.
measure() {
    local side="$1" log="$2" memory="$3" sampler="" own=0 before start end
    shift 4
    if has_cgroups; then mkdir "$group"; else running_before="$(tool_processes)"; fi

    # Dusk drives the app that `php artisan serve` serves, so the server is part of its run. It starts,
    # and answers a first request, before the clock does.
    if [[ "$side" == dusk ]]; then
        (cd "${apps[dusk]}" && in_group php artisan serve --host=127.0.0.1 --port=8000) > "$log.serve" 2>&1 &
        curl -s -o /dev/null --retry 100 --retry-delay 0 --retry-max-time 20 --retry-connrefused http://127.0.0.1:8000/
        own=$(left_processes | wc -l)
    fi
    if [[ -n "$memory" ]]; then
        sudo python3 "$here/memory.py" "$group" > "$memory" &
        sampler=$!
    fi

    # The clock starts inside the cgroup, since joining it takes about 25 ms.
    before=$(cpu_seconds)
    (cd "${apps[$side]}" && in_group "$BASH" -c 'echo "$EPOCHREALTIME" > "$0"; exec "$@"' "$log.start" "$@") > "$log" 2>&1 || true
    end=$EPOCHREALTIME
    cpu=$(cpu_seconds)
    start=$(< "$log.start")
    seconds=$(bc <<< "$end - $start")
    sleep 1
    left=$(($(left_processes | wc -l) - own))
    left_cpu=""
    if has_cgroups; then
        left_cpu=$(bc <<< "$(cpu_seconds) - $cpu")
        cpu=$(bc <<< "$cpu - $before")
    fi

    stop_run
    if [[ -n "$sampler" ]]; then wait "$sampler"; fi
    count_tests "$log"
}

# Read the last counts in a log of libtest, as text or JSON, Pest, or PHPUnit.
last_match() { pattern="$1" perl -ne 'while (/$ENV{pattern}/g) { $last = $& } END { print $last // "" }'; }
count_tests() {
    local plain total
    plain="$(perl -pe 's/\e\[[0-9;]*m//g' "$1")"
    passed=$(last_match '"passed": ?\K\d+|\d+(?= passed)|OK \(\K\d+(?= tests?)' <<< "$plain")
    failed=$(last_match '"failed": ?\K\d+|\d+(?= failed)|(Failures|Errors): \K\d+' <<< "$plain")
    total=$(last_match '^Tests: \K\d+(?=, Assertions)' <<< "$plain")
    failed="${failed:-0}"
    passed="${passed:-$((${total:-$failed} - failed))}"
}
