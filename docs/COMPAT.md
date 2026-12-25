# Compatibility with geohash2 1.1

geocrumb reproduces the public interface of the Python package
[geohash2 1.1](https://pypi.org/project/geohash2/1.1/) (AGPL-3.0-or-later). "Same" means the same
name, signature, default, result (every character of a string and every bit of a float), exception
type and exception message.

Migration is one import:

```diff
- import geohash2
+ import geocrumb as geohash2
```

`from geohash2.geohash import encode` becomes `from geocrumb.geohash import encode`.

Evidence: geohash2 has no test suite of its own, so the evidence is recorded and live behaviour.
`tests/test_golden.py` replays the 30,301 recorded calls of `docs/spec/golden.jsonl`;
`tests/test_differential.py` compares geocrumb with an installed geohash2 1.1 on 60,000 seeded
random calls, on Python 3.10, 3.12, 3.13, 3.14 and 3.15.

## Functions

| Name | Status | Checked by |
|---|---|---|
| `encode(latitude, longitude, precision=12)` | same | golden `enc_*`, `test_encode` |
| `decode(geohash)` | same: two strings, e.g. `('42.6', '-5.6')`, `('90.', '180.')`, `('-0', '-0')` | golden `dec_*`, `test_decode` |
| `decode_exactly(geohash)` | same: latitude, longitude and the error of each, as floats | golden `dx_*`, `test_decode` |
| `geohash2.geohash` (submodule) | same three functions, as `geocrumb.geohash` | `test_surface` |

## Behaviour that is easy to miss

| Behaviour | Status | Checked by |
|---|---|---|
| A coordinate exactly on a cell edge belongs to the lower cell: `encode(0, 0)` is `'7zzzzzzzzzzz'` | same | golden `enc_edges`, property tests |
| Coordinates off the globe act as the nearest edge; NaN acts as the lowest one; nothing is raised | same | golden `enc_random_*` |
| `Decimal`, `Fraction`, large `int` and numpy coordinates compare by exact value | same | golden `enc_value_types`, `test_exact_types_equal_python_comparison` |
| Any other type is compared by its own `>`, once per bit, longitude first; a bad type raises at the first bit that needs it | same | golden `enc_order`, `test_a_subclass_is_compared_once_per_bit` |
| A fractional `precision` rounds up; zero, negative and NaN give `''` | same | golden `enc_precision_types` |
| `decode` keeps the digits the cell supports, rounds ties to even, and strips trailing zeros but not the point | same | golden `dec_near_tie`, `dec_exhaustive_0_2` |
| Decoding is case-sensitive; an invalid character raises `KeyError` holding it | same | golden `invalid_char` |
| Any iterable of characters decodes; items are pulled one at a time | same | golden `decode_types`, `test_items_are_pulled_one_at_a_time` |
| From 433 characters on, `decode` raises `ValueError` with the interpreter's own message | same | golden `dec_underflow_boundary` |

## Differences

| What | geohash2 1.1 | geocrumb |
|---|---|---|
| `encode` with an infinite `precision` | never returns, and memory grows until the process ends | `OverflowError: precision must be finite` (`test_infinite_precision_is_refused`) |
| Kind of function | Python functions | built-in functions: the same `inspect.signature`, name and pickling, but no `__code__`, and used as a class attribute they do not bind `self` |
| Submodule contents | also `log10`, a private alphabet string and a private lookup dict | absent |
| `__version__`, `__all__` | absent | present |
| Installed dependencies | `docutils` | none |
| Tracebacks | show geohash2's Python frames | end at your call |
| Python versions | any Python 3 | CPython 3.10 or newer |
