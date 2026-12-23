"""Print a cgroup's peak memory as JSON: python3 memory.py /sys/fs/cgroup/browser-bench/run

Adds up the PSS of every process in the cgroup, which splits a shared page between the processes that
map it, about ten times a second until the cgroup is removed. Needs root, since Chrome's sandboxed
processes hide their memory from other users.
"""

import json
import sys
import time
from collections import Counter

group = sys.argv[1]
peak = {"mib": 0, "processes": 0, "by_program": {}}
samples = 0


def read(path):
    with open(path) as file:
        return file.read()


while True:
    started = time.monotonic()
    try:
        pids = read(f"{group}/cgroup.procs").split()
    except OSError:
        break

    programs = Counter()
    count = 0
    for pid in pids:
        try:
            rollup = read(f"/proc/{pid}/smaps_rollup")
            name = read(f"/proc/{pid}/comm").strip()
        except OSError:
            continue  # It has exited.
        if "\nPss:" not in rollup:
            continue
        programs[name] += int(rollup.split("\nPss:")[1].split()[0])
        count += 1

    samples += 1
    total = sum(programs.values()) / 1024
    if total > peak["mib"]:
        by_program = {name: round(kib / 1024, 1) for name, kib in programs.most_common()}
        peak = {"mib": round(total, 1), "processes": count, "by_program": by_program}
    time.sleep(max(0, 0.1 - (time.monotonic() - started)))

print(json.dumps({**peak, "samples": samples}))
