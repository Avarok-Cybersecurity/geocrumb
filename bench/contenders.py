"""The packages compared. All four expose `encode(latitude, longitude, precision)` and
`decode_exactly(geohash)`; only geohash2 and geocrumb return text from `decode`.
bench/requirements.txt pins the versions."""

import importlib
from dataclasses import dataclass
from importlib.metadata import version
from typing import Any

MODULES = {
    "geocrumb": "geocrumb",
    "geohash2": "geohash2",
    "python-geohash": "geohash",
    "pygeohash": "pygeohash",
}
NAMES = tuple(MODULES)


@dataclass(frozen=True)
class Contender:
    id: str
    version: str
    module: Any


def load(name: str) -> Contender:
    if name not in MODULES:
        raise SystemExit(f"unknown contender {name}")
    return Contender(name, version(name), importlib.import_module(MODULES[name]))
