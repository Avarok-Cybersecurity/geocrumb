"""geocrumb against geohash2 1.1 installed as a black-box oracle, on seeded random inputs.
Skipped when geohash2 is not installed; the CI differential job fails if anything is skipped."""

import math
import random
import struct

import pytest

import geocrumb

oracle = pytest.importorskip("geohash2")

ALPHABET = "0123456789bcdefghjkmnpqrstuvwxyz"
SEEDS = range(8)
CASES = 2500


def coordinate(rng, limit):
    kind = rng.randrange(5)
    if kind == 0:
        return rng.uniform(-limit, limit)
    if kind == 1:  # any 64-bit pattern: NaN payloads, subnormals, huge magnitudes
        return struct.unpack("<d", struct.pack("<Q", rng.getrandbits(64)))[0]
    if kind == 2:
        return round(rng.uniform(-limit, limit), rng.randrange(7))
    if kind == 3:
        return rng.randint(-200, 200)
    bits = rng.randrange(1, 40)  # on, or one ulp beside, a cell edge
    edge = rng.randrange(2**bits + 1) * 2 * limit / 2**bits - limit
    return rng.choice([edge, math.nextafter(edge, math.inf), math.nextafter(edge, -math.inf)])


def outcome(function, *args):
    try:
        return repr(function(*args))
    except Exception as error:  # noqa: BLE001 - errors are part of the comparison
        return (type(error).__name__, str(error), repr(error.args))


@pytest.mark.parametrize("seed", SEEDS)
def test_encode(seed):
    rng = random.Random(seed)
    for _ in range(CASES):
        args = (coordinate(rng, 90.0), coordinate(rng, 180.0), rng.choice([12, rng.randrange(13), rng.randrange(70)]))
        assert outcome(geocrumb.encode, *args) == outcome(oracle.encode, *args), args


@pytest.mark.parametrize("name", ["decode", "decode_exactly"])
@pytest.mark.parametrize("seed", SEEDS)
def test_decode(seed, name):
    rng = random.Random(seed)
    for _ in range(CASES):
        length = rng.choice([rng.randrange(13), rng.randrange(30), rng.randrange(450) if rng.random() < 0.1 else 12])
        text = "".join(rng.choices(ALPHABET, k=length))
        if rng.random() < 0.05:
            at = rng.randrange(len(text) + 1)
            text = text[:at] + rng.choice("ailoEZ -\n\u00e9") + text[at:]
        assert outcome(getattr(geocrumb, name), text) == outcome(getattr(oracle, name), text), text
