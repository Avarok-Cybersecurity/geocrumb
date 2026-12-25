from collections.abc import Iterable
from decimal import Decimal
from fractions import Fraction
from typing import SupportsFloat, Union

_Number = Union[float, Decimal, Fraction, SupportsFloat]

def encode(latitude: _Number, longitude: _Number, precision: _Number = 12) -> str: ...
def decode(geohash: Iterable[str]) -> tuple[str, str]: ...
def decode_exactly(geohash: Iterable[str]) -> tuple[float, float, float, float]: ...
