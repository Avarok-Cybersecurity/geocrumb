# 04 Proof

geohash2 1.1 ships no test suite, so there is no upstream suite to run. The claim "same results"
rests on these checks, all run in CI on every pull request:

| Check | What it establishes |
|---|---|
| `tests/test_golden.py` | 30,301 calls recorded from geohash2 1.1, replayed with exact strings, float `repr`s, exception types, messages and arguments. One job runs on CPython 3.13.3, where they were recorded, and fails if any case is skipped. |
| `tests/test_differential.py` | 60,000 seeded random calls compared with an installed geohash2 1.1, on five Python versions: random bit patterns, points on and one unit beside cell edges, long geohashes, invalid characters. |
| `crates/geocrumb-core/tests/properties.rs` | The integer path equals bisection, short geohashes are prefixes of long ones, text equals the standard library's exact formatting, and centres encode back to their geohash up to 20 characters. |
| `crates/geocrumb-core` unit tests | The number of decimals equals the recorded table for all 1,082 possible non-zero errors; rounding ties and zero stripping. |
| `tests/test_api.py` | Signatures, pickling, evaluation order, one comparison per bit, interruption, and the documented differences. |
| `fuzz/fuzz_targets/roundtrip.rs` | Arbitrary floats and bytes: no panic, the two encoders agree, decoding accepts exactly the alphabet. |

## Negative controls

Each of these changes was made, seen to fail, and undone:

| Broken on purpose | What failed |
|---|---|
| a value on a cell edge goes to the upper cell | 3 core tests, 5 Python tests |
| rounding ties go up instead of to even | 1 core test, 3 Python tests |
| the error of a long geohash is taken from the interval instead of by halving | 1 core test, 9 Python tests |
| decoder items are converted to `str` before the lookup | 1 Python test |

## What is not proven

The recorded and random cases sample an unbounded input space. No difference outside
[COMPAT.md](../COMPAT.md) is known; that does not prove there are none.
