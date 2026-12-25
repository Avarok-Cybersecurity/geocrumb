"""geocrumb: encode and decode geohashes, computed by a Rust core.

A drop-in replacement for the interface of geohash2 1.1.
"""

from . import geohash
from .geohash import decode, decode_exactly, encode

__all__ = ["decode", "decode_exactly", "encode", "geohash"]

__version__ = "0.1.0"
