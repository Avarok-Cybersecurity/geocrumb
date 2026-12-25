# geocrumb design

geocrumb is a Python library that encodes and decodes geohashes with the interface and the results
of the Python package geohash2 1.1, computed by a Rust core. These notes describe how it is built
and how its claims are proven. The chapters:

| Chapter | What it covers |
|---|---|
| [01 Interface](design/01-interface.md) | the exact interface matched, where it is specified, what differs |
| [02 Architecture](design/02-architecture.md) | the Rust core, the PyO3 binding, the Python package |
| [03 Speed](design/03-speed.md) | why it is faster, and why the shortcuts are exact |
| [04 Proof](design/04-proof.md) | recorded behaviours, differential and property tests, fuzzing, negative controls |
| [05 Benchmarks](design/05-bench.md) | workloads, method, runner and the raw data |

The behaviour being matched is written down in
[`docs/spec/`](https://github.com/Avarok-Cybersecurity/geocrumb/tree/main/docs/spec), a black-box
specification produced before any implementation existed (see
[NOTICE](https://github.com/Avarok-Cybersecurity/geocrumb/blob/main/NOTICE)). Item-by-item
compatibility is in [COMPAT.md](COMPAT.md).

## Rules the code follows

- The core (`crates/geocrumb-core`) is `no_std` + `alloc`, performs no I/O and knows nothing about
  Python. Where Python must do a comparison, it reaches the core as a closure.
- `#![forbid(unsafe_code)]` in both crates; every tracked source file is at most 250 lines
  (`scripts/guards.sh`, run in CI).
- One source for each fact: the benchmark charts and tables are generated from the committed JSON
  Lines; the compatibility table names the test that checks each row.
- The checks were shown to fail against deliberately broken code (chapter 04).
