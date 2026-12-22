#!/usr/bin/env python3
"""Measures every suite against one commit of the framework, and writes one JSON line per run to `results/<commit>/`.

    python3 bench.py all [rounds] [ref]  everything below, on the latest commit of `browser-testing` or on another ref
    python3 bench.py framework [ref]  fetch that commit into `framework/`, and build the server
    python3 bench.py check            open one page with every tool, to find what isn't installed
    python3 bench.py compile          clean and incremental build times
    python3 bench.py suites [rounds]  the 100 tests at 1 and 8 workers
    python3 bench.py probes [rounds]  the startup and the cost of a step
    python3 bench.py memory [rounds]  the peak memory of the 100 tests at 1 and 8 workers
    python3 bench.py broken           what a failing test prints
    python3 bench.py report           the machine, the versions, and the tables, also in `results/<commit>/report.md`

TOOLS=laravel,viewpoint limits a command to those tools. `all` replaces what it measured before on the same
commit, and the other commands add to it.
"""
import ctypes, json, os, pathlib, platform, re, shutil, statistics, subprocess, sys, tempfile, time

HERE = pathlib.Path(__file__).resolve().parent
REPOSITORY, BRANCH = "https://github.com/nunomaduro/rust-framework", "browser-testing"
COMMIT = HERE / "framework/COMMIT"  # the hash, date, and subject of the commit in `framework/`
TOOLS = {
    "laravel": "app", "playwright-rs": "suites/playwright-rs", "chromiumoxide": "suites/chromiumoxide",
    "viewpoint": "suites/viewpoint", "thirtyfour": "suites/thirtyfour", "headless_chrome": "suites/headless_chrome",
}
LINUX = sys.platform == "linux"
RUN = os.getpid()  # marks the processes that this script starts
RUN_LIMIT = 900


def chrome():
    """The newest headless shell that the framework's install command installed. Every tool drives it."""
    shells = pathlib.Path.home().glob(".agent-browser/browsers/chrome-headless-shell/*/*/chrome-headless-shell")
    version = lambda path: [int(part) for part in path.parts[-3].rsplit("-", 1)[1].split(".")]
    return str(max(shells, key=version, default="chrome-headless-shell"))


def results():
    if not COMMIT.exists():
        sys.exit("`framework/` is missing: run `python3 bench.py framework` first")
    directory = HERE / "results" / COMMIT.read_text()[:7]
    directory.mkdir(parents=True, exist_ok=True)
    return directory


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
    return {**os.environ, "CHROME": chrome(), "BROWSER_EXECUTABLE_PATH": chrome(), "BROWSER_MAX_SESSIONS": str(workers), "RUSTC_BOOTSTRAP": "1", "STATE_OF_ART": str(RUN)}


def record(kind, **row):
    with open(results() / f"{kind}.jsonl", "a") as file:
        file.write(json.dumps(row) + "\n")
    print(kind, {k: v for k, v in row.items() if k != "tests"}, flush=True)


def processes():
    ps = subprocess.Popen(["ps", "-axo", "pid=,ppid=,rss=,command="], stdout=subprocess.PIPE, text=True)
    rows = (line.split(None, 3) for line in ps.communicate()[0].splitlines())
    return {int(r[0]): (int(r[1]), int(r[2]), r[3] if len(r) > 3 else "") for r in rows if int(r[0]) != ps.pid}


def adopt_orphans():
    """Makes this script the parent of every process that a run leaves behind, instead of init.

    Chrome overwrites the environment of its helpers on Linux, so STATE_OF_ART can't find them there.
    """
    PR_SET_CHILD_SUBREAPER = 36
    if ctypes.CDLL(None, use_errno=True).prctl(PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0) != 0:
        raise OSError(ctypes.get_errno(), "prctl")


def reap():
    """Collects the orphans that ended, which would otherwise count as running."""
    try:
        while os.waitpid(-1, os.WNOHANG)[0]:
            pass
    except ChildProcessError:
        pass


def marked():
    """On macOS, the processes that inherited STATE_OF_ART."""
    out = subprocess.run(["ps", "-axEo", "pid=,command="], capture_output=True, text=True).stdout
    return {int(line.split(None, 1)[0]) for line in out.splitlines() if f"STATE_OF_ART={RUN}" in line}


def ours(rows):
    """The processes of this benchmark, and of nobody else: other sessions may drive the same browsers."""
    family = {RUN} if LINUX else {RUN} | marked()
    while children := {pid for pid, (parent, _, _) in rows.items() if parent in family} - family:
        family |= children
    return (family & set(rows)) - {RUN}


def settle():
    """Counts what a run leaves behind 3 seconds after it ends, and stops it, so the next run starts alone."""
    deadline = time.time() + 3
    reap()
    while (left := ours(processes())) and time.time() < deadline:
        time.sleep(0.2)
        reap()
    for pid in left:
        try:
            os.kill(pid, 15)
        except ProcessLookupError:
            pass
    while ours(processes()) and time.time() < deadline + 10:
        time.sleep(0.2)
        reap()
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
    """The proportional set size on Linux, and what Activity Monitor calls Memory on macOS.

    Unlike the resident size, neither counts a shared page once per process.
    """
    if LINUX:
        try:
            rollup = pathlib.Path(f"/proc/{pid}/smaps_rollup").read_text()
        except OSError:
            return 0
        return int(re.search(r"^Pss:\s+(\d+)", rollup, re.M)[1]) * 1024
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
                        family = ours(rows)
                        total = sum(map(footprint, family))
                        if total > peak["footprint"]:
                            peak.update(footprint=total, processes=len(family))
                        peak["resident"] = max(peak["resident"], sum(rows[pid][1] * 1024 for pid in family if pid in rows))
                        time.sleep(0.1)

                run(tool, path, workers, "-q", sample=sample)
                record("memory", tool=tool, workers=workers, footprint_mb=round(peak["footprint"] / 2**20),
                       resident_mb=round(peak["resident"] / 2**20), processes=peak["processes"])


def framework(ref):
    """Replaces `framework/` with a snapshot, since the branch changes, and is rebased, while people work on it."""
    target = HERE / "framework"
    with tempfile.TemporaryDirectory() as clone:
        git = lambda *arguments, **options: subprocess.run(["git", "-C", clone, *arguments], check=True, **options)
        git("init", "--quiet")
        git("fetch", "--quiet", "--depth=1", REPOSITORY, ref)
        shutil.rmtree(target, ignore_errors=True)
        target.mkdir()
        archive = git("archive", "FETCH_HEAD", capture_output=True).stdout
        # Without --touch, files keep the commit's date, and Cargo takes an older commit for one it has built.
        subprocess.run(["tar", "-x", "--touch", "-C", target], input=archive, check=True)
        COMMIT.write_text(git("log", "-1", "--format=%H %cI %s", "FETCH_HEAD", capture_output=True, text=True).stdout)
    print("framework", COMMIT.read_text().strip(), flush=True)
    subprocess.run(["cargo", "build", "--release", "--bin", "server"], cwd=HERE / "app", check=True)


def check():
    """Opens one page with every tool, so a missing browser or driver fails now and not an hour later."""
    broken = False
    for tool in tools():
        output, *_ = run(tool, binary(tool), 1, "--ignored", "--exact", "--nocapture", "probes::startup")
        works = "first step at" in output
        print(f"check {tool}: {'works' if works else output}", flush=True)
        broken |= not works
    if broken:
        sys.exit(1)


def forget():
    """Drops what an earlier run on this commit measured for these tools."""
    for path in results().glob("*.jsonl"):
        rows = path.read_text().splitlines(keepends=True)
        path.write_text("".join(row for row in rows if json.loads(row)["tool"] not in tools()))


def everything(rounds, ref):
    framework(ref)
    check()
    forget()
    compile_times()
    suites(rounds)
    probes(rounds)
    memory(min(rounds, 3))
    broken()
    report()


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
        directory = results() / "broken"
        directory.mkdir(exist_ok=True)
        (directory / f"{tool}.txt").write_text(output)
        print(f"=== {tool}\n{output}")


def versions():
    first = lambda *command: subprocess.run(command, capture_output=True, text=True).stdout.strip().splitlines()[0]
    if LINUX:
        cpu = re.search(r"model name\s*: (.*)", pathlib.Path("/proc/cpuinfo").read_text())[1]
        system = platform.freedesktop_os_release()["PRETTY_NAME"]
    else:
        cpu, system = first("sysctl", "-n", "machdep.cpu.brand_string"), f"macOS {platform.mac_ver()[0]}"
    memory = os.sysconf("SC_PAGE_SIZE") * os.sysconf("SC_PHYS_PAGES") / 2**30
    crates = [re.search(r'^(\S+) = "=(.*)"', (HERE / TOOLS[t] / "Cargo.toml").read_text(), re.M) for t in TOOLS if t != "laravel"]
    commit, date, subject = COMMIT.read_text().strip().split(" ", 2)
    return [f"Framework: {commit[:7]} ({date[:10]}, {subject})", f"Machine: {cpu}, {os.cpu_count()} CPUs, {memory:.0f} GB",
            f"System: {system}, {platform.machine()}", f"Chrome: {first(chrome(), '--version')}",
            f"Driver: {first('agent-browser', '--version')}", f"Compiler: {first('rustc', '--version')}",
            "Crates: " + ", ".join(f"{crate[1]} {crate[2]}" for crate in crates)]


def code_lines(*paths):
    lines = (line.strip() for path in paths for line in path.read_text().splitlines())
    return sum(1 for line in lines if line and not line.startswith("//"))


def report():
    def rows(kind):
        path = results() / f"{kind}.jsonl"
        return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []

    def spread(values):
        shown = lambda value: f"{value:.0f}" if value >= 100 else f"{value:.3g}"
        if len(values) < 2:
            return f"{shown(values[0])} (n=1)" if values else "–"
        return f"{shown(statistics.median(values))} ({shown(min(values))}–{shown(max(values))}, n={len(values)})"

    data, found, used, built = rows("suites"), rows("probes"), rows("memory"), rows("compile")
    names = [tool for tool in TOOLS if any(r["tool"] == tool for r in data)]
    crews = [(workers, f"{workers} worker{'s' * (workers > 1)}") for workers in (1, 8)]
    table = [["", *names]]
    row = lambda title, cell: table.append([title, *map(cell, names)])
    for workers, crew in crews:
        row(f"100 tests, {crew}, s", lambda t: spread([r["seconds"] for r in data if r["tool"] == t and r["workers"] == workers]))
    for group in ("short", "medium", "long"):
        row(f"one {group} test, 1 worker, ms", lambda t: spread([
            1000 * seconds for r in data if r["tool"] == t and r["workers"] == 1
            for test, seconds in r["tests"].items() if test.startswith(f"{group}::")]))
    for probe, title in (("startup", "process start to first step, ms"), ("two_hundred_steps", "one step of 200, ms")):
        row(title, lambda t: spread([r["milliseconds"] for r in found if r["tool"] == t and r["probe"] == probe and "milliseconds" in r]))
    for workers, crew in crews:
        row(f"peak memory, {crew}, MB", lambda t: spread([r["footprint_mb"] for r in used if r["tool"] == t and r["workers"] == workers]))
    for key in ("clean", "after_an_edit"):
        row(f"compile, {key.replace('_', ' ')}, s", lambda t: str(next((r[key] for r in reversed(built) if r["tool"] == t), "–")))
    for workers, crew in crews:
        runs = lambda t: [r for r in data if r["tool"] == t and r["workers"] == workers]
        row(f"failures, {crew}", lambda t: f"{sum(100 - r['ran'] + len(r['failed']) for r in runs(t))} of {100 * len(runs(t))}")
        row(f"processes left after a run, {crew} (median)", lambda t: f"{statistics.median([r['left'] for r in runs(t)] or [0]):g}")
    tests = lambda t: HERE / TOOLS[t] / "tests/browser"
    row("lines of test code", lambda t: str(code_lines(*(tests(t) / f"{group}.rs" for group in ("short", "medium", "long")))))
    row("lines of support code", lambda t: str(code_lines(tests(t) / "support.rs", *([] if t == "laravel" else [HERE / "suites/common/server.rs"]))))

    lines = [f"- {line}" for line in versions()] + [""]
    for index, cells in enumerate(table):
        lines.append("| " + " | ".join(cells) + " |")
        if index == 0:
            lines.append("|" + " --- |" * len(cells))
    lines += ["", "What failed:", ""]
    counts = {}
    for r in data:
        for test, message in r["failed"].items():
            counts.setdefault((r["tool"], r["workers"], message[:160]), []).append(test)
    for (tool, workers, message), failed in sorted(counts.items()):
        lines.append(f"- {tool}, {workers} workers, {len(failed)}×: {message} ({', '.join(sorted(set(failed)))})")
    text = "\n".join(lines) + "\n"
    (results() / "report.md").write_text(text)
    print(text)


if __name__ == "__main__":
    if LINUX:
        adopt_orphans()
    command, *rest = sys.argv[1:] or ["help"]
    rounds = next((int(word) for word in rest if word.isdigit()), 5)
    ref = next((word for word in rest if not word.isdigit()), BRANCH)
    actions = {"all": lambda: everything(rounds, ref), "framework": lambda: framework(ref), "check": check, "compile": compile_times, "suites": lambda: suites(rounds), "probes": lambda: probes(rounds),
               "memory": lambda: memory(rounds), "broken": broken, "report": report}
    actions.get(command, lambda: print(__doc__))()
