# geohash2 1.1: overview (clean-room specification)

Written by the spec author (the "dirty side") from public metadata, the README, the licence file,
`help()` / `dir()` output and black-box experiments. Nothing here comes from the package's
implementation source. See `SOURCES.md` for the protocol.

## Identity

| Item | Value |
|---|---|
| PyPI name | `geohash2` |
| Version | `1.1` (only release examined). The sole file is the sdist `geohash2-1.1.tar.gz`, uploaded 2017-07-06T13:43:07Z, 15,364 bytes, sha256 `0ed0583b1f4fc329f96d807c9a4cd895c7eed2c35479ac7b4a50725249997bda`. There is no wheel. |
| Import name | `geohash2`: a package (a directory with an `__init__`) plus one submodule, `geohash2.geohash` |
| Summary (PyPI) | "(Geohash fixed for python3) Module to decode/encode Geohashes to/from latitude and longitude." |
| Authors (metadata) | Leonard Norrgard, Barthelemy Delemotte |
| Home page | https://github.com/dbarthe/geohash/ (now `DBarthe/geohash`, last push 2017-07-06, commit `acfc0e2f`, 0 issues and 0 pull requests ever filed) |
| Licence | `LICENSE.txt` in the sdist is the **GNU Affero General Public License, Version 3, 19 November 2007** (sha256 of the file `57c8ff33c9c0cfc3ef00e650a1cc910d7ee479a8bc509f6c9209a7c2a11399d6`). The README, the PKG-INFO `License:` field and the module docstring all say "version 3 of the License, or (at your option) any later version", so the licence is **AGPL-3.0-or-later**. PyPI `license_expression` is unset. GitHub reports `AGPL-3.0`. |
| Copyright lines (README and module docstring) | (C) 2008 and (C) 2015 Leonard Norrgard |
| Declared dependency | Installed metadata says `Requires-Dist: docutils>=0.3`. pip installs docutils, but importing `geohash2` does **not** import docutils, because it is absent from `sys.modules` afterwards. The PKG-INFO in the sdist uses Metadata-Version 1.0 and lists no dependency. |
| `requires_python` | unset. There are no classifiers. |

## Python versions it installs and runs on

The sdist built and installed cleanly, and identical behaviour was confirmed, on these CPython
versions (macOS arm64):
**3.9.25, 3.10.22, 3.11.18, 3.12.16, 3.13.3, 3.14.11, 3.15.3**. Every one of the 30,301 golden
cases was evaluated on all seven versions. The only differences are two CPython error messages
that changed in 3.14, both documented in `02-decode.md`. The 20 cases that use numpy were run on
3.13 only.

## Public surface

### `import geohash2`

`dir(geohash2)` lists only the module dunders plus these four non-dunder names:

| Name | Kind | Notes |
|---|---|---|
| `encode` | function | The same object as `geohash2.geohash.encode`. See `01-encode.md`. |
| `decode` | function | The same object as `geohash2.geohash.decode`. See `02-decode.md`. |
| `decode_exactly` | function | The same object as `geohash2.geohash.decode_exactly`. See `03-decode-exactly.md`. |
| `geohash` | module | The submodule `geohash2.geohash`. It appears because the package imports it. |

- No `__version__`, `__all__` or `__author__`: `geohash2.__version__` raises `AttributeError`.
  The version is available only through `importlib.metadata.version("geohash2")`, which returns
  `'1.1'`.
- `from geohash2 import *` binds `decode`, `decode_exactly`, `encode`, `geohash`.
- `geohash2.__doc__` is the AGPL licence notice (copyright lines plus the standard
  three-paragraph AGPL notice). It is the same string as `geohash2.geohash.__doc__`.
- The functions are plain Python functions (`type(...) is function`), with `__module__ ==
  'geohash2.geohash'` and `__qualname__` equal to their names.

### `geohash2.geohash` (submodule)

`dir()` also shows these non-dunder names:

| Name | Kind | Observed value / meaning |
|---|---|---|
| `encode`, `decode`, `decode_exactly` | functions | as above |
| `log10` | builtin | the same object as `math.log10` (re-exported by the import) |
| `__base32` | str | `'0123456789bcdefghjkmnpqrstuvwxyz'`, the 32-character geohash alphabet |
| `__decodemap` | dict | 32 entries mapping each alphabet character (str, lower case) to its index 0..31. There are no upper-case keys. |

The last two names begin with a double underscore, so `from geohash2.geohash import *` skips
them. That star import binds `decode`, `decode_exactly`, `encode`, `log10`. A faithful clone
should expose `geohash2.geohash`-equivalent names only if drop-in submodule compatibility is
wanted. They are not part of the documented API.

### Docstrings (paraphrased; write your own wording)

- `encode(latitude, longitude, precision=12)`: encodes a position given as float latitude and
  longitude into a geohash whose length in characters is `precision`.
- `decode(geohash)`: returns two strings, latitude and longitude, keeping only the digits that
  the cell's precision supports and with trailing zeros removed.
- `decode_exactly(geohash)`: returns four floats: latitude, longitude, and the plus/minus error
  of each (both positive).

The README holds the only doctest-style examples (no test suite exists; see `test-suite.md`):

| Call | Printed result |
|---|---|
| `encode(42.6, -5.6)` | `ezs42e44yx96` |
| `encode(42.6, -5.6, precision=5)` | `ezs42` |
| `decode('ezs42')` | `('42.6', '-5.6')` |
| `decode_exactly('ezs42')` | `(42.60498046875, -5.60302734375, 0.02197265625, 0.02197265625)` |

## File map of this spec

| File | Content |
|---|---|
| `01-encode.md` | `encode` |
| `02-decode.md` | `decode` inputs, errors, return type |
| `03-decode-exactly.md` | `decode_exactly` |
| `04-decode-strings.md` | **the exact rule for the strings `decode` returns** |
| `decimals-by-error-level.tsv` | the decimal count for every possible error value (1,082 levels plus the zero row) |
| `05-edge-cases.md` | table of notable input/output pairs |
| `06-algorithm.md` | the published geohash algorithm and how geohash2 relates to it |
| `golden.jsonl`, `golden-format.md` | 30,301 machine-readable cases |
| `performance-claims.md` | speed claims (none) and baseline timings |
| `test-suite.md` | test-suite verdict (none) |
| `SOURCES.md` | sources and protocol |
