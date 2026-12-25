"""Reads the tagged values of docs/spec/golden.jsonl (the tags are in docs/spec/golden-format.md)."""

import decimal
import fractions
from typing import Any


class StrSub(str):
    """A trivial str subclass, as the corpus uses."""


class Shown:
    """Stands for an object the corpus recorded only by its repr (an exception class)."""

    def __init__(self, text: str) -> None:
        self._text = text

    def __repr__(self) -> str:
        return self._text


def _numpy(tag: str, body: Any) -> Any:
    import numpy as np

    if tag == "np.array":
        return np.array([decode_value(item) for item in body])
    if tag == "np.array0d":
        return np.array(float(body))
    if tag == "np.int64":
        return np.int64(int(body))
    return {"np.float64": np.float64, "np.float32": np.float32}[tag](body)


_BUILDERS = {
    "float": float,
    "bigint": int,
    "tuple": lambda body: tuple(decode_value(item) for item in body),
    "bytes": bytes.fromhex,
    "bytearray": bytearray.fromhex,
    "decimal": decimal.Decimal,
    "fraction": fractions.Fraction,
    "complex": lambda body: complex(*(decode_value(part) for part in body)),
    "iter": iter,
    "dict_keys": lambda body: dict.fromkeys(decode_value(item) for item in body),
    "set": lambda body: {decode_value(item) for item in body},
    "strsub": StrSub,
    "repr": Shown,
}


def decode_value(value: Any) -> Any:
    if isinstance(value, list):
        return [decode_value(item) for item in value]
    if not isinstance(value, dict):
        return value
    ((tag, body),) = value.items()
    return _numpy(tag, body) if tag.startswith("np.") else _BUILDERS[tag](body)
