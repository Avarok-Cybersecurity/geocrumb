"""The benchmark workloads: one function called once per input, in a list comprehension, as a
caller processing a column of points would. The inputs are seeded and are the same for every
contender; bench/run.py checks geocrumb's results against geohash2's before timing anything."""

import random
from dataclasses import dataclass
from decimal import Decimal
from typing import Any, Callable, Dict, Tuple

import contenders

CALLS = 100_000
SEED = 20261225
EVERY = contenders.NAMES
TEXT = ("geocrumb", "geohash2")  # the two whose API has this call or accepts this input
ALPHABET = "0123456789bcdefghjkmnpqrstuvwxyz"


@dataclass(frozen=True)
class Workload:
    contenders: Tuple[str, ...]
    prepare: Callable[[], list]
    loop: Callable[[Any, list], list]

    def run(self, contender: contenders.Contender) -> list:
        return self.loop(contender.module, self.prepare())


def points() -> list:
    rng = random.Random(SEED)
    return [(rng.uniform(-90, 90), rng.uniform(-180, 180)) for _ in range(CALLS)]


def decimal_points() -> list:
    return [(Decimal(repr(lat)), Decimal(repr(lon))) for lat, lon in points()]


def hashes(length: int) -> Callable[[], list]:
    def prepare() -> list:
        rng = random.Random(SEED)
        return ["".join(rng.choices(ALPHABET, k=length)) for _ in range(CALLS)]
    return prepare


def encode_default(module: Any, inputs: list) -> list:
    encode = module.encode
    return [encode(lat, lon) for lat, lon in inputs]


def encode_at(precision: int) -> Callable[[Any, list], list]:
    def loop(module: Any, inputs: list) -> list:
        encode = module.encode
        return [encode(lat, lon, precision) for lat, lon in inputs]
    return loop


def decode(module: Any, inputs: list) -> list:
    function = module.decode
    return [function(text) for text in inputs]


def decode_exactly(module: Any, inputs: list) -> list:
    function = module.decode_exactly
    return [function(text) for text in inputs]


WORKLOADS: Dict[str, Workload] = {
    "encode": Workload(EVERY, points, encode_default),
    "encode-5": Workload(EVERY, points, encode_at(5)),
    "decode": Workload(TEXT, hashes(12), decode),
    "decode-5": Workload(TEXT, hashes(5), decode),
    "decode-exactly": Workload(EVERY, hashes(12), decode_exactly),
    "encode-30": Workload(TEXT, points, encode_at(30)),
    "decode-30": Workload(TEXT, hashes(30), decode),
    "encode-decimal": Workload(TEXT, decimal_points, encode_default),
}
NAMES = tuple(WORKLOADS)
