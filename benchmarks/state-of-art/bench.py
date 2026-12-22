#!/usr/bin/env python3
"""Measures every suite, and writes one JSON line per run to `results/`.

    python3 bench.py compile          clean and incremental build times
    python3 bench.py suites [rounds]  the 100 tests at 1 and 8 workers
    python3 bench.py probes [rounds]  the startup and the cost of a step
    python3 bench.py memory [rounds]  the peak memory of the 100 tests at 1 and 8 workers
    python3 bench.py broken           what a failing test prints
    python3 bench.py report           the tables, from the results

TOOLS=laravel,viewpoint limits a command to those tools. A command adds to the results that are there.
"""
import ctypes, json, os, pathlib, re, statistics, subprocess, sys, time

HERE = pathlib.Path(__file__).resolve().parent
RESULTS = HERE / "results"
TOOLS = {
    "laravel": "app", "playwright-rs": "suites/playwright-rs", "chromiumoxide": "suites/chromiumoxide",
    "viewpoint": "suites/viewpoint", "thirtyfour": "suites/thirtyfour", "headless_chrome": "suites/headless_chrome",
}
CHROME = pathlib.Path.home() / ".agent-browser/browsers/chrome-headless-shell/mac_arm-159.0.8154.112/chrome-headless-shell-mac-arm64/chrome-headless-shell"
RUN = os.getpid()  # marks the processes that this script starts
RUN_LIMIT = 900


def tools():
    chosen = os.environ.get("TOOLS")
    return chosen.split(",") if chosen else list(TOOLS)


def cargo(tool, *extra):
    return ["cargo", "test", "--release", "--test", "browser", "--no-run", *extra]


def binary(tool):
    out = subprocess.run(cargo(tool, "--message-format=json"), cwd=HERE / TOOLS[tool], check=True, capture_output=True, text=True).stdout
    messages = [json.loads(line) for line in out.splitlines()]
    return next(m["executable"] for m in messages if m.get("executable") and m["target"]["name"] == "browser")


def environment(workers):
    return {**os.environ, "CHROME": str(CHROME), "BROWSER_MAX_SESSIONS": str(workers), "RUSTC_BOOTSTRAP": "1", "STATE_OF_ART": str(RUN)}


def record(kind, **row):
    RESULTS.mkdir(exist_ok=True)
    with open(RESULTS / f"{kind}.jsonl", "a") as file:
        file.write(json.dumps(row) + "\n")
    print(kind, {k: v for k, v in row.items() if k != "tests"}, flush=True)


def processes():
    out = subprocess.run(["ps", "-axo", "pid=,ppid=,rss=,command="], capture_output=True, text=True).stdout
    rows = (line.split(None, 3) for line in out.splitlines())
    return {int(r[0]): (int(r[1]), int(r[2]), r[3] if len(r) > 3 else "") for r in rows}


def ours(rows, root=None):
    """The processes of this benchmark, and of nobody else: other sessions may drive the same browsers.

    A run's processes inherit STATE_OF_ART, which `ps -E` shows, and their children are theirs too.
    """
    out = subprocess.run(["ps", "-axEo", "pid=,command="], capture_output=True, text=True).stdout
    family = {int(line.split(None, 1)[0]) for line in out.splitlines() if f"STATE_OF_ART={RUN}" in line}
    family |= {root} if root else set()
    for _ in range(5):
        family |= {pid for pid, (parent, _, _) in rows.items() if parent in family}
    return (family & set(rows)) - {os.getpid()}


def settle():
    """Counts what a run leaves behind 3 seconds after it ends, and stops it, so the next run starts alone."""
    deadline = time.time() + 3
    while (left := ours(processes())) and time.time() < deadline:
        time.sleep(0.2)
    for pid in left:
        try:
            os.kill(pid, 15)
        except ProcessLookupError:
            pass
    while ours(processes()) and time.time() < deadline + 10:
        time.sleep(0.2)
    return len(left)


def run(tool, path, workers, *arguments, sample=None):
    command = [path, f"--test-threads={workers}", *arguments]
    started = time.time()
    clock = time.perf_counter()
    process = subprocess.Popen(command, cwd=HERE / TOOLS[tool], env=environment(workers), stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT if sample is None else subprocess.DEVNULL, text=True)
    try:
        if sample:
            sample(process)
        output, _ = process.communicate(timeout=RUN_LIMIT)
    except subprocess.TimeoutExpired:
        process.kill()
        output, _ = process.communicate()
    seconds = time.perf_counter() - clock
    return output, started, seconds, settle()


JSON = ["-Z", "unstable-options", "--format", "json", "--report-time"]


def outcome(output):
    tests, failed = {}, {}
    for line in output.splitlines():
        try:
            event = json.loads(line)
        except ValueError:
            continue
        if isinstance(event, dict) and event.get("type") == "test" and event["event"] in ("ok", "failed", "timeout"):
            if event["event"] == "timeout":
                continue
            tests[event["name"]] = event["exec_time"]
            if event["event"] == "failed":
                text = re.sub(r"\s+", " ", event.get("stdout", ""))
                failed[event["name"]] = re.sub(r"^.*panicked at \S+ ", "", text)[:300]
    return tests, failed


def suites(rounds):
    paths = {tool: binary(tool) for tool in tools()}
    for number in range(rounds):
        order = tools()[number % len(paths):] + tools()[:number % len(paths)]
        for workers in (8, 1):
            for tool in order:
                output, _, seconds, left = run(tool, paths[tool], workers, *JSON)
                tests, failed = outcome(output)
                record("suites", tool=tool, workers=workers, seconds=round(seconds, 3), ran=len(tests), failed=failed,
                       left=left, load=round(os.getloadavg()[0], 2), tests=tests)


def probes(rounds):
    paths = {tool: binary(tool) for tool in tools()}
    for _ in range(rounds):
        for tool, path in paths.items():
            for probe, pattern in (("startup", r"first step at ([\d.]+)"), ("two_hundred_steps", r"200 steps took ([\d.]+)")):
                output, started, _, _ = run(tool, path, 1, "--ignored", "--exact", "--nocapture", f"probes::{probe}")
                found = re.search(pattern, output)
                if not found:
                    record("probes", tool=tool, probe=probe, error=output[-600:])
                    continue
                value = float(found[1])
                value = value - started * 1000 if probe == "startup" else value * 1000 / 200
                record("probes", tool=tool, probe=probe, milliseconds=round(value, 2))


class Usage(ctypes.Structure):  # rusage_info_v0
    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [(name, ctypes.c_uint64) for name in (
        "user", "system", "idle_wakeups", "interrupt_wakeups", "pageins", "wired", "resident", "footprint", "started", "exited")]


def footprint(pid):
    """What Activity Monitor calls Memory. Unlike the resident size, it counts shared pages once."""
    usage = Usage()
    return usage.footprint if ctypes.CDLL(None).proc_pid_rusage(pid, 0, ctypes.byref(usage)) == 0 else 0


def memory(rounds):
    paths = {tool: binary(tool) for tool in tools()}
    for _ in range(rounds):
        for workers in (8, 1):
            for tool, path in paths.items():
                peak = {"footprint": 0, "resident": 0, "processes": 0}

                def sample(process):
                    while process.poll() is None:
                        rows = processes()
                        family = ours(rows, process.pid)
                        total = sum(map(footprint, family))
                        if total > peak["footprint"]:
                            peak.update(footprint=total, processes=len(family))
                        peak["resident"] = max(peak["resident"], sum(rows[pid][1] * 1024 for pid in family if pid in rows))
                        time.sleep(0.1)

                run(tool, path, workers, "-q", sample=sample)
                record("memory", tool=tool, workers=workers, footprint_mb=round(peak["footprint"] / 2**20),
                       resident_mb=round(peak["resident"] / 2**20), processes=peak["processes"])


def compile_times():
    def build(name, command, directory, touch):
        subprocess.run(["cargo", "fetch"], cwd=directory, check=True, capture_output=True)
        subprocess.run(["cargo", "clean"], cwd=directory, check=True, capture_output=True)
        times = []
        for _ in range(2):
            clock = time.perf_counter()
            subprocess.run(command, cwd=directory, check=True, capture_output=True)
            times.append(round(time.perf_counter() - clock, 1))
            (directory / touch).touch()
        record("compile", tool=name, clean=times[0], after_an_edit=times[1])

    for tool in tools():
        build(tool, cargo(tool), HERE / TOOLS[tool], "tests/browser/short.rs")
    build("the server", ["cargo", "build", "--release", "--bin", "server"], HERE / "app", "src/lib.rs")


def broken():
    for tool in tools():
        output, *_ = run(tool, binary(tool), 1, "--ignored", "--exact", "probes::broken")
        (RESULTS / "broken").mkdir(parents=True, exist_ok=True)
        (RESULTS / "broken" / f"{tool}.txt").write_text(output)
        print(f"=== {tool}\n{output}")


def report():
    rows = lambda kind: [json.loads(line) for line in open(RESULTS / f"{kind}.jsonl")]
    spread = lambda values, unit="": f"{statistics.median(values):.4g}{unit} ({min(values):.4g}–{max(values):.4g}, n={len(values)})" if values else "–"
    names = list(TOOLS)
    table = [["", *names]]
    group = {}
    for name in ("short", "medium", "long"):
        group[name] = lambda test, name=name: test.startswith(name + "::")
    data = rows("suites")
    for workers in (1, 8):
        table.append([f"100 tests, {workers} worker{'s' * (workers > 1)}, s"] + [
            spread([r["seconds"] for r in data if r["tool"] == t and r["workers"] == workers]) for t in names])
    for name, inside in group.items():
        table.append([f"median {name} test, 1 worker, ms"] + [
            "{:.0f}".format(1000 * statistics.median(s for r in data if r["tool"] == t and r["workers"] == 1 for k, s in r["tests"].items() if inside(k))) for t in names])
    for probe in ("startup", "two_hundred_steps"):
        found = rows("probes")
        table.append([{"startup": "start to first step, ms", "two_hundred_steps": "one step of 200, ms"}[probe]] + [
            spread([r["milliseconds"] for r in found if r["tool"] == t and r["probe"] == probe and "milliseconds" in r]) for t in names])
    for workers in (1, 8):
        table.append([f"peak memory, {workers} worker{'s' * (workers > 1)}, MB"] + [
            spread([r["footprint_mb"] for r in rows("memory") if r["tool"] == t and r["workers"] == workers]) for t in names])
    for workers in (1, 8):
        table.append([f"failures, {workers} worker{'s' * (workers > 1)}"] + [
            "{} of {}".format(sum(len(r["failed"]) for r in data if r["tool"] == t and r["workers"] == workers),
                              sum(r["ran"] for r in data if r["tool"] == t and r["workers"] == workers)) for t in names])
    table.append(["processes left after a run (median)"] + [str(statistics.median(r["left"] for r in data if r["tool"] == t)) for t in names])
    for key in ("clean", "after_an_edit"):
        table.append([f"compile, {key.replace('_', ' ')}, s"] + [str(next((r[key] for r in reversed(rows("compile")) if r["tool"] == t), "–")) for t in names])
    for index, line in enumerate(table):
        print("| " + " | ".join(line) + " |")
        if index == 0:
            print("|" + " --- |" * len(line))
    print("\nWhat failed:")
    counts = {}
    for r in data:
        for test, message in r["failed"].items():
            key = (r["tool"], r["workers"], message[:110])
            counts.setdefault(key, []).append(test)
    for (tool, workers, message), tests in sorted(counts.items()):
        print(f"- {tool}, {workers} workers, {len(tests)}×: {message} ({', '.join(sorted(set(tests)))[:160]})")


if __name__ == "__main__":
    command, *rest = sys.argv[1:] or ["help"]
    rounds = int(rest[0]) if rest else 5
    actions = {"compile": compile_times, "suites": lambda: suites(rounds), "probes": lambda: probes(rounds),
               "memory": lambda: memory(rounds), "broken": broken, "report": report}
    actions.get(command, lambda: print(__doc__))()
