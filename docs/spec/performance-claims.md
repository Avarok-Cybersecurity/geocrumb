# Performance claims and baseline timings

## Claims in public material

**None.** The PyPI description, the README, PKG-INFO, the docstrings and the GitHub repository
page make no claim about speed, complexity or benchmarks. The only adjective in the package's
own text is "(Geohash fixed for python3)". geohash2 is pure Python: the sdist ships only `.py`
files and no compiled extension.

## Baseline timings (measured by the spec author)

Method: one process; inputs generated beforehand with `random.Random(7)`; each workload is a list
comprehension calling the function 1,000,000 times. Each workload was timed 5 times with
`time.perf_counter()`, and the median is reported. All five runs are shown because the machine
was heavily loaded.

| Workload (1,000,000 calls) | Median of 5 | Per call | All 5 runs (s) |
|---|---|---|---|
| `encode(lat, lon)`: default precision (12); lat uniform(-90, 90), lon uniform(-180, 180) | **10.50 s** | 10.5 µs | 41.30, 19.72, 10.31, 10.35, 10.50 |
| `encode(lat, lon, 12)`: precision 12 passed explicitly (the same work as the default) | **11.96 s** | 12.0 µs | 10.42, 11.96, 12.80, 10.93, 12.29 |
| `decode(h)`: random valid hashes of length 12 | **15.65 s** | 15.7 µs | 15.65, 29.82, 18.79, 10.89, 10.79 |
| `decode_exactly(h)`: random valid hashes of length 12 | **12.82 s** | 12.8 µs | 10.54, 12.72, 13.83, 12.82, 17.48 |

Environment:

- Machine: Apple M3 Max, 16 cores, 64 GiB RAM, macOS 27.2 (arm64).
- Python: CPython 3.13.3 (Homebrew build, Clang 17), venv with geohash2 1.1 built from the sdist.
- **Load:** `uptime` at the start was `12:47 up 31 days, 19:14, 1 user, load averages: 102.45 91.33
  73.74`; at the end, `12:53 … load averages: 52.40 69.76 70.07`. The machine was heavily
  oversubscribed by unrelated work, so these numbers are noisy. The fastest runs (about 10.3 to
  10.8 s for every workload) are probably closer to unloaded performance. Comparisons with a
  reimplementation should be measured side by side, in the same process and at the same time.

Note: the default precision is 12, so "default" and "precision 12" are the same work. Their
difference shows how much the load varied.
