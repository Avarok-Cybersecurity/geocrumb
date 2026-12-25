# Test suite of geohash2 1.1

## Verdict: there is no test suite

- **sdist** (`geohash2-1.1.tar.gz`, sha256 `0ed0583b…97bda`) file list, from `tar tzvf`:
  `geohash2/__init__.py`, `geohash2/geohash.py`, `LICENSE.txt`, `setup.cfg`, `setup.py`,
  `MANIFEST.in`, `PKG-INFO`, `README.rst`, and `geohash2.egg-info/` (`top_level.txt`,
  `SOURCES.txt`, `PKG-INFO`, `requires.txt`, `dependency_links.txt`). No `test*` file, no `tests/`
  directory and no tox, pytest or nose configuration. `SOURCES.txt` lists the same files.
- **GitHub repository** (`DBarthe/geohash`, master at `acfc0e2fcdc7fdef4d4072ec3837a8c0c25777e7`,
  2017-07-06) tree listing via the GitHub API: `.gitignore`, `LICENSE.txt`, `MANIFEST.in`,
  `README.rst`, `geohash2/__init__.py`, `geohash2/geohash.py`, `setup.py`. No tests. No CI
  configuration.
- **Installed package:** `pip show -f geohash2` lists only `geohash2/__init__.py`,
  `geohash2/geohash.py` and dist-info metadata.

So there are no test file names to record, no test licence, no command, no test count, and no
imported names.

## Doctests

- `help(geohash2)` / `help(geohash2.geohash)`: the three function docstrings and the module
  docstring hold **no** `>>>` examples, so there are 0 doctests in docstrings.
- `README.rst` holds **4** interactive examples in `>>>` form, each wrapped in a `print(...)`
  call: `encode(42.6, -5.6)`, `encode(42.6, -5.6, precision=5)`, `decode('ezs42')` and
  `decode_exactly('ezs42')`. They are listed with their printed output in `00-overview.md`. The
  README is **not** wired up as a doctest anywhere. Running it by hand with
  `python -I -m doctest -v README.rst` (on 3.9, 3.13 and 3.15) counts **5 examples**, the
  `import geohash2` line plus the 4 calls: **4 pass and 1 fails**. The failure is
  `decode_exactly('ezs42')` and is purely cosmetic. Because of the README's `print(…, '\n',
  value)` form, print's separator puts one space before the tuple on the second line, and the
  README's expected output leaves that space out. The tuple itself,
  `(42.60498046875, -5.60302734375, 0.02197265625, 0.02197265625)`, matches exactly. A clone gives
  the same 4/1 result.

## Consequence for the clean side

The behavioural oracle is the golden file (`golden.jsonl`, 30,301 cases) together with the rules
in `01` to `04`. There is no upstream test suite to port or to license.
