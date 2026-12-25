"""One benchmark cell in one fresh process: prepare the inputs, run the whole loop once to warm
up (imports, caches, allocator), then time it. Prints one JSON object."""

import argparse
import json
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import contenders  # noqa: E402
import workloads  # noqa: E402


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--contender", required=True, choices=contenders.NAMES)
    parser.add_argument("--workload", required=True, choices=workloads.NAMES)
    args = parser.parse_args()
    contender = contenders.load(args.contender)
    workload = workloads.WORKLOADS[args.workload]
    inputs = workload.prepare()
    workload.loop(contender.module, inputs)
    start = time.perf_counter_ns()
    workload.loop(contender.module, inputs)
    elapsed = time.perf_counter_ns() - start
    print(json.dumps({
        "contender": contender.id,
        "version": contender.version,
        "workload": args.workload,
        "calls": len(inputs),
        "seconds": elapsed / 1e9,
        "ns": elapsed / len(inputs),
    }))


if __name__ == "__main__":
    main()
