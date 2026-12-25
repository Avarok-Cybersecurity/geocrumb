# `golden.jsonl` format

30,301 lines (5.9 MB), one JSON object per line, ASCII-only (`ensure_ascii`). The inputs come
from a deterministic generator (Python `random.Random(20261225)`, plus fixed lists and an
exhaustive enumeration of every string of length 0 to 2). Outputs were recorded by calling
geohash2 1.1. Count by function: `decode` 14,831; `encode` 8,062; `decode_exactly` 7,408.

## Fields

| Field | Always? | Meaning |
|---|---|---|
| `fn` | yes | `"encode"`, `"decode"` or `"decode_exactly"`, called as `geohash2.<fn>(*args, **kwargs)` |
| `args` | yes | JSON array of positional arguments (tagged values, see below) |
| `kwargs` | yes | JSON object of keyword arguments (tagged values) |
| `group` | yes | label for the generator family, e.g. `dec_random_3_24`, `enc_edges`, `invalid_char`, `dec_near_tie`, `dec_underflow_boundary`. Informational only. |
| `result` | one of | the return value (tagged) |
| `raises` | one of | `{"type": <exception class __name__>, "module": <class __module__>, "message": str(e), "args": [tagged e.args]}`. `module` is `"builtins"` except for `decimal.InvalidOperation` (`"decimal"`). |
| `recorded_on` | yes | the CPython version `result`/`raises` were recorded on: `"3.13.3"` |
| `differs_on` | rarely | object mapping another CPython version (e.g. `"3.14.11"`) to that version's `{"result": …}` or `{"raises": …}` where it differs from the recorded one. Absent means identical on 3.9.25, 3.10.22, 3.11.18, 3.12.16, 3.13.3, 3.14.11 and 3.15.3. **50 lines carry it:** 48 are length ≥ 433 `decode` calls (zero-error ValueError message) and 2 are unhashable items (`[['e']]`). |
| `requires` | rarely | `"numpy"`: these 20 cases construct numpy values. They were recorded on 3.13.3 only, since numpy was not installed in the other labs. Skip them if numpy is unavailable. |

## Value tags

A JSON `string`, `true`/`false`, `null` and integers with |n| < 2^53 stand for themselves (`str`,
`bool`, `None`, `int`). A JSON array stands for a Python `list`. Every other Python value is a
one-key object:

| Tag | Python value | Example |
|---|---|---|
| `{"float": s}` | `float(s)`, where `s` is `repr(x)`, so `"nan"`, `"inf"`, `"-inf"`, `"-0.0"` and every finite value round-trip exactly. **All floats are tagged**, including results. | `{"float": "42.60498046875"}` |
| `{"bigint": s}` | `int(s)` (used when \|n\| ≥ 2^53) | `{"bigint": "1000…"}` |
| `{"tuple": [...]}` | `tuple(...)` of tagged items | `decode` results: `{"tuple": ["42.6", "-5.6"]}` |
| `{"bytes": hex}` | `bytes.fromhex(hex)` | `{"bytes": "657a733432"}` = `b'ezs42'` |
| `{"bytearray": hex}` | `bytearray.fromhex(hex)` | |
| `{"decimal": s}` | `decimal.Decimal(s)` | `{"decimal": "NaN"}` |
| `{"fraction": s}` | `fractions.Fraction(s)` | `{"fraction": "7/2"}` |
| `{"complex": [re, im]}` | `complex(re, im)` | |
| `{"iter": s}` | `iter(s)`, a fresh str iterator | |
| `{"dict_keys": [..]}` | a dict whose keys are the items (values `None`) | |
| `{"set": [..]}` | `set(...)` (only the empty set is used) | |
| `{"strsub": s}` | an instance of a trivial `str` subclass with value `s` | |
| `{"np.float64": s}` | `numpy.float64(s)` | |
| `{"np.float32": s}` | `numpy.float32(s)`, built from the **string** `s` | |
| `{"np.int64": s}` | `numpy.int64(int(s))` | |
| `{"np.array": [..]}` | `numpy.array([...])` | |
| `{"np.array0d": s}` | `numpy.array(float(s))` | |
| `{"repr": s}` | only inside `raises.args`: an object that is not data (the `decimal.InvalidOperation` class), recorded by `repr` | `[{"repr": "<class 'decimal.InvalidOperation'>"}]` |

## How to check an implementation

For each line: decode the args and kwargs, call the function, then either compare the encoded
result with `result` exactly (string equality for str; `repr` equality for floats, so that
`-0.0` and the last bit are checked), or check that the exception class name equals
`raises.type` and that `str(e)` equals `raises.message`. Where `differs_on` has an entry for your
interpreter's version, or the nearest version listed (the ≥ 3.14 messages hold for 3.14 and
3.15), expect that entry instead. For `KeyError` also compare `e.args` with `raises.args`, since
`str(e)` alone cannot tell `KeyError('1')` from `KeyError(1)`.

**Excluded on purpose:** `encode(..., precision=float('inf'))` and
`precision=Decimal('Infinity')`, which never return (see `01-encode.md`).

## Group inventory

| Group | Count | What |
|---|---|---|
| `dec_exhaustive_0_2` / `dx_exhaustive_0_2` | 1,057 each | every hash of length 0, 1, 2 |
| `dec_random_3_24` / `dx_random_3_24` | 400 / 200 per length | random valid hashes |
| `dec_long_25_432` / `dx_long_25_440` | 500 / 250 | long hashes, very long decimal strings |
| `dec_underflow_boundary` / `dx_underflow_boundary` | 72 each | lengths 430 to 500 around the length-433 zero-error boundary |
| `dec_extremes` / `dx_extremes` | 2,560 / 1,280 | runs toward the poles, antimeridian, equator and prime meridian, lengths 1 to 40 |
| `dec_near_tie` | 1,500 | centres within 2e-3 of a decimal rounding tie |
| `invalid_char` | 630 | invalid characters (upper case, `a i l o`, whitespace, punctuation, non-ASCII) inserted in valid hashes |
| `decode_types`, `decode_sig` | 52 + 9 | non-str inputs and argument errors |
| `enc_random_default`, `enc_random_prec`, `enc_random_prec_kw`, `enc_random_long` | 7,000 total | random and adversarial coordinates (special floats, subnormals, random bit patterns, dyadic split points) |
| `enc_edges` | 900 | 20 × 15 latitude/longitude edge grid × precision {default, 5, 60} |
| `enc_precision_types` | 43 | every kind of precision value |
| `enc_value_types` | 105 | every kind of coordinate value |
| `enc_order`, `enc_sig` | 6 + 8 | evaluation order and argument errors |
