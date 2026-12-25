# Sources and clean-room protocol

Spec author: the "dirty side" agent, working in a lab directory the implementer never opened.
Date: 2026-12-25.

## Sources used

| Source | Identifier | What was taken from it |
|---|---|---|
| PyPI JSON metadata | https://pypi.org/pypi/geohash2/1.1/json (fetched 2026-12-25) | name, version, summary, licence field, home page, empty `requires_python` and classifiers, file list, upload time, sha256 |
| sdist | https://files.pythonhosted.org/packages/3e/0d/c40ea785cc5fa33c2f1e796ee02e763207140542d7aae2c6ea413358c092/geohash2-1.1.tar.gz, 15,364 bytes, **sha256 `0ed0583b1f4fc329f96d807c9a4cd895c7eed2c35479ac7b4a50725249997bda`** (matches PyPI) | file listing (`tar tzvf`); the contents of `LICENSE.txt`, `PKG-INFO`, `README.rst` and `geohash2.egg-info/SOURCES.txt` only |
| `LICENSE.txt` | sha256 `57c8ff33c9c0cfc3ef00e650a1cc910d7ee479a8bc509f6c9209a7c2a11399d6`; GNU AGPL v3, 19 November 2007 | licence identification |
| `README.rst` (sdist) | as shipped in 1.1 | examples, licence statement, history note |
| GitHub repository metadata | `DBarthe/geohash`, master commit `acfc0e2fcdc7fdef4d4072ec3837a8c0c25777e7` (2017-07-06, "update for python 3"), via `gh api` | description, licence id, last push, **tree file names only**, issue and PR counts (0 and 0) |
| Installed package introspection | `pip install geohash2==1.1` on CPython 3.9.25, 3.10.22, 3.11.18, 3.12.16, 3.13.3, 3.14.11, 3.15.3 | `dir()`, `help()` docstrings, `inspect.signature`, the values of module attributes (`__base32`, `__decodemap`, `log10`), `pip show -f` file list, `importlib.metadata` |
| Black-box experiments | lab scripts `tools/probe.py`, `c1`–`c5.py`, `validate_exhaustive.py`, `validate_random.py`, `validate_adv.py`, `golden_cases.py`, `golden_eval.py`, `golden_merge.py`, `edge_table.py`, `bench.py` | every behavioural statement in this spec |
| Wikipedia, "Geohash" | https://en.wikipedia.org/wiki/Geohash (read 2026-12-25) | history, alphabet, interleaving order, bisection, the error-margin concept, precision table |
| geohash.org | https://geohash.org/site/tips.html | **not used**: on 2026-12-25 it returned a 301 redirect to an unrelated third-party domain, which was not followed |
| numpy (lab only) | the latest numpy from PyPI, installed into the 3.13 venv | used to build numpy inputs |

## Protocol followed

**Read:** PyPI metadata; the sdist's LICENSE.txt, PKG-INFO, README.rst and egg-info SOURCES.txt;
sdist and repository file **names**; `help()`, `dir()` and `inspect.signature` output; the values
of public and module-level attributes; Wikipedia's Geohash article.

**Not read:** `geohash2/__init__.py`, `geohash2/geohash.py`, `setup.py`, `setup.cfg`,
`MANIFEST.in` or `requires.txt`, whether in the sdist, the installed package or on GitHub. No
`inspect.getsource`, no `__code__` or bytecode inspection, no `.pyc` disassembly. There are no
test files, so none were read.

**How the rules were derived:** each rule was guessed from black-box output and the published
algorithm, then written as an independent lab model. The model was checked against the real
functions on large generated input sets (counts in `01`, `03`, `04`). Negative controls checked
that the validation can tell rival rules apart. Nothing in this spec is pasted code. API names,
argument names and exception messages are recorded exactly because they are interface.

## Protocol incident (disclosed)

Once, at about 12:46 local time, a lab harness without exception handling let a Python traceback
reach the terminal while evaluating `encode(42.6, -5.6, Decimal('NaN'))`. CPython tracebacks
quote the source line being executed, so **one line of `geohash2/geohash.py` (line 87) was
displayed**: the loop condition that compares the current output length with `precision`. What
it showed had already been established black-box before the incident: the error message
`'<' not supported between instances of 'int' and 'NoneType'` for `precision=None`, the ceil
behaviour for float precisions, `''` for NaN precision and the hang for `+inf` (all in `c1.py` and
`c3.py`). It added nothing to the spec. `01-encode.md` describes the precision behaviour only
through those observations, not through the displayed line. After the incident, every harness
installs an exception hook that prints only the exception type and message, and every call is
wrapped so that no traceback can be printed again. No other source line was ever displayed.

## Lab contents (dirty side, not to be given to the implementer)

The lab directory: venvs `venv39` to `venv315`, `sdist/` (the tarball and
the four extracted permitted files), `tools/` (lab scripts including the validation model),
`cases.jsonl`, `res_*.json` (per-version raw results), `logs_val_*.txt`, `bench.txt`,
`edge313.md`, `edge315.md`, `digits_table.md`, `pypi-1.1.json`.
