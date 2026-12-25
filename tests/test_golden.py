"""Replays every case of docs/spec/golden.jsonl, recorded from geohash2 1.1 on CPython 3.13.3."""

import collections
import decimal
import importlib.util
import json
import pathlib
import sys

import pytest

import geocrumb
from golden_values import decode_value

GOLDEN = pathlib.Path(__file__).resolve().parent.parent / "docs" / "spec" / "golden.jsonl"
GROUPS = collections.defaultdict(list)
for line in GOLDEN.read_text(encoding="utf-8").splitlines():
    record = json.loads(line)
    GROUPS[record["group"], record.get("requires")].append(record)


def expected(case):
    """The outcome on this interpreter. The two messages CPython reworded in 3.14 carry both."""
    if sys.version_info >= (3, 14) and "differs_on" in case:
        return case["differs_on"]["3.14.11"]
    return case


def outcome(case):
    args = [decode_value(arg) for arg in case["args"]]
    kwargs = {name: decode_value(value) for name, value in case["kwargs"].items()}
    try:
        return repr(getattr(geocrumb, case["fn"])(*args, **kwargs))
    except Exception as error:  # noqa: BLE001 - the corpus records every exception
        return (type(error).__module__, type(error).__name__, str(error), repr(list(error.args)))


def python_decimal_nan_comparison():
    """A CPython built without libmpdec falls back to its Python decimal, which words the same
    exception differently. geohash2 passes the interpreter's own exception on, and so does geocrumb."""
    with pytest.raises(decimal.InvalidOperation) as raised:
        decimal.Decimal("NaN") < 0.0
    return ("decimal", "InvalidOperation", str(raised.value), repr(list(raised.value.args)))


def wanted(case):
    case = expected(case)
    if "raises" not in case:
        return repr(decode_value(case["result"]))
    raises = case["raises"]
    if raises["module"] == "decimal" and importlib.util.find_spec("_decimal") is None:
        return python_decimal_nan_comparison()
    return (raises["module"], raises["type"], raises["message"], repr(decode_value(raises["args"])))


def test_corpus_size():
    assert sum(len(cases) for cases in GROUPS.values()) == 30301


@pytest.mark.parametrize("group", GROUPS, ids=lambda group: group[0])
def test_golden(group):
    if group[1]:
        pytest.importorskip(group[1])
    wrong = [
        (case["fn"], case["args"], case["kwargs"], got, want)
        for case in GROUPS[group]
        if (got := outcome(case)) != (want := wanted(case))
    ]
    assert not wrong, f"{len(wrong)} of {len(GROUPS[group])} differ, first: {wrong[:3]}"
