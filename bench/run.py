"""Runs every benchmark cell in fresh processes and appends one JSON line per process to --out.

Usage: python bench/run.py --max-load N --out results.jsonl

It first checks that geocrumb and geohash2 return identical results for every workload. Before each process it waits for the 1-minute load average to fall to --max-load
(required; the load is recorded in every line). Any difference, or a load that stays higher,
stops the run. Within a repetition the contenders run back to back, so each comparison is made
under the same machine conditions. The published results come from GitHub-hosted runners
(.github/workflows/bench.yml), never from a developer machine.
"""

import argparse
import json
import os
import platform
import re
import subprocess
import sys
import time
from pathlib import Path
from typing import Any, Dict

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import contenders  # noqa: E402
import workloads  # noqa: E402

LOAD_WAIT = 3600  # seconds to wait for the load to fall before giving up
REPS = 5  # fresh processes per cell; each cell reports their median


def command(*args: str) -> str:
    return subprocess.run(args, check=True, capture_output=True, text=True).stdout.strip()


def machine() -> Dict[str, Any]:
    system = platform.system()
    if system == "Darwin":
        cpu = command("sysctl", "-n", "machdep.cpu.brand_string")
        ram = int(command("sysctl", "-n", "hw.memsize"))
    elif system == "Linux":
        info = Path("/proc/cpuinfo").read_text()
        cpu = re.search(r"model name\s*:\s*(.*)", info).group(1)  # type: ignore[union-attr]
        ram = int(re.search(r"MemTotal:\s*(\d+)", Path("/proc/meminfo").read_text()).group(1)) * 1024  # type: ignore[union-attr]
    else:
        raise SystemExit(f"no machine probe for {system}")
    return {
        "machine": cpu.strip(),
        "cores": os.cpu_count(),
        "ramGB": round(ram / 2**30),
        "os": f"{system} {platform.release()} {platform.machine()}",
        "python": platform.python_version(),
        "host": "GitHub-hosted runner" if os.environ.get("GITHUB_ACTIONS") == "true" else "local",
    }


def check_load(max_load: float) -> float:
    """Waits (up to LOAD_WAIT seconds) for the 1-minute load to fall to max_load; returns it."""
    deadline = time.monotonic() + LOAD_WAIT
    while True:
        load1 = os.getloadavg()[0]
        if load1 <= max_load:
            return load1
        if time.monotonic() > deadline:
            raise SystemExit(f"1-minute load is {load1:.2f} (limit {max_load}); not benchmarking")
        time.sleep(10)


def verify() -> None:
    for name in workloads.NAMES:
        workload = workloads.WORKLOADS[name]
        results = [workload.run(contenders.load(who)) for who in ("geocrumb", "geohash2")]
        if repr(results[0]) != repr(results[1]):
            raise SystemExit(f"geocrumb and geohash2 differ on {name}")
        print(f"verified: {name} identical to geohash2 on {len(results[0])} calls")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--max-load", required=True, type=float, help="highest 1-minute load to start a process at")
    parser.add_argument("--out", required=True, type=Path, help="JSON Lines file to append to")
    args = parser.parse_args()
    check_load(args.max_load)
    verify()
    info = machine()
    with args.out.open("a", encoding="utf-8") as sink:
        for name in workloads.NAMES:
            who = workloads.WORKLOADS[name].contenders
            for rep, contender in ((r, c) for r in range(1, REPS + 1) for c in who):
                load1 = check_load(args.max_load)
                result = command(sys.executable, str(HERE / "cell.py"), "--contender", contender, "--workload", name)
                record = {**json.loads(result), "rep": rep, "load1": round(load1, 2), **info}
                sink.write(json.dumps(record) + "\n")
                sink.flush()
                print(f"{contender:>14} {name:>18} rep {rep}: {record['ns']:.0f} ns")
    print(f"wrote {args.out}")


if __name__ == "__main__":
    main()
