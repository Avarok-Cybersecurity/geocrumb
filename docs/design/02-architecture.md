# 02 Architecture

| Part | Role |
|---|---|
| `crates/geocrumb-core` | geohash arithmetic: `no_std`, no dependencies |
| `crates/geocrumb-py` | the PyO3 extension `geocrumb._geocrumb`: argument handling only |
| `python/geocrumb` | the package: re-exports, type stubs |

## Core

- `short.rs`: geohashes of up to 12 characters. A coordinate becomes a 30-bit cell index in one
  step; `morton.rs` interleaves the two indices; characters are 5-bit slices of the result.
- `bisect.rs`: the published bisection in binary64, one character at a time, for longer geohashes.
  It asks a closure whether the coordinate is above each midpoint, so a caller can answer with a
  float comparison or with a Python one.
- `text.rs`: a centre as decimal text. Short geohashes use one 64-bit integer division and no heap
  allocation; longer ones use the standard library's exact formatter.
- `hash.rs`: chooses between the two by length.

## Binding

Each argument is classified once.

- Exact `float`, `int` and `bool` coordinates become a binary64 number. An integer beyond 2^53 is
  clamped there, which no comparison with a midpoint within ±180 can detect.
- Exact `Decimal`, `Fraction` and `numpy.float64` coordinates are reduced to one float by a single
  comparison (chapter 03).
- Anything else is compared by Python, once per bit, in geohash2's order, so user-defined
  comparisons and their exceptions behave the same.
- An exact `str` made only of alphabet characters decodes directly. Every other argument is
  iterated and looked up in a Python dict, so `KeyError`, "not iterable" and "unhashable" errors
  are raised by Python itself, with the wording of the running interpreter.

Very long outputs check for signals every 65,536 characters, so Ctrl-C works.

The extension uses the stable ABI of CPython 3.10, the first with fast calls in the limited API, so
one wheel per platform serves every later version.
