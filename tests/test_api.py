"""The module surface, laziness and the documented differences (docs/COMPAT.md)."""

import inspect
import pickle
import random
import signal
import sys
from decimal import Decimal, localcontext
from fractions import Fraction

import pytest

import geocrumb
import geocrumb.geohash


def test_surface():
    assert geocrumb.__all__ == ["decode", "decode_exactly", "encode", "geohash"]
    for name in ("decode", "decode_exactly", "encode"):
        function = getattr(geocrumb, name)
        assert function is getattr(geocrumb.geohash, name)
        assert function.__name__ == name and function.__doc__
        assert pickle.loads(pickle.dumps(function)) is function


def test_signatures():
    assert str(inspect.signature(geocrumb.encode)) == "(latitude, longitude, precision=12)"
    assert str(inspect.signature(geocrumb.decode)) == "(geohash)"
    assert str(inspect.signature(geocrumb.decode_exactly)) == "(geohash)"


def test_quick_start():
    assert geocrumb.encode(42.6, -5.6) == "ezs42e44yx96"
    assert geocrumb.encode(42.6, -5.6, precision=5) == "ezs42"
    assert geocrumb.decode("ezs42") == ("42.6", "-5.6")
    assert geocrumb.decode_exactly("ezs42") == (42.60498046875, -5.60302734375, 0.02197265625, 0.02197265625)


@pytest.mark.parametrize("infinite", [float("inf"), Decimal("Infinity")])
def test_infinite_precision_is_refused(infinite):
    with pytest.raises(OverflowError, match="^precision must be finite$"):
        geocrumb.encode(1.0, 2.0, infinite)


def test_items_are_pulled_one_at_a_time():
    items = iter("ezAsz")
    with pytest.raises(KeyError) as caught:
        geocrumb.decode(items)
    assert caught.value.args == ("A",)
    assert list(items) == ["s", "z"]


def test_an_error_inside_the_iterable_propagates():
    def broken():
        yield "e"
        raise LookupError("source")

    with pytest.raises(LookupError, match="^source$"):
        geocrumb.decode_exactly(broken())


class Recorder(float):
    """A float subclass: its own comparison must be used, once per bit."""

    seen: list

    def __gt__(self, other):
        self.seen.append(other)
        return float.__gt__(self, other)


def test_a_subclass_is_compared_once_per_bit():
    latitude, longitude = Recorder(42.6), Recorder(-5.6)
    latitude.seen, longitude.seen = [], []
    assert geocrumb.encode(latitude, longitude, 5) == "ezs42"
    assert longitude.seen[:3] == [0.0, -90.0, -45.0] and len(longitude.seen) == 13
    assert latitude.seen[:3] == [0.0, 45.0, 22.5] and len(latitude.seen) == 12


class SlowDecimal(Decimal):
    """Not exactly Decimal, so Python compares it with every midpoint."""


class SlowFraction(Fraction):
    pass


def test_exact_types_equal_python_comparison():
    """Decimal and Fraction are reduced to one float; a subclass takes the bit-by-bit path."""
    rng = random.Random(7)
    for _ in range(3000):
        bits = rng.randrange(1, 45)
        edge = Fraction(rng.randrange(2**bits + 1) * 360, 2**bits) - 180
        nudge = rng.choice([0, 1, -1]) * Fraction(1, 10 ** rng.randrange(1, 40))
        exact = edge + nudge
        with localcontext() as context:
            context.prec = 80
            number = Decimal(exact.numerator) / Decimal(exact.denominator)
        for fast, slow in ((exact, SlowFraction(exact)), (number, SlowDecimal(number))):
            assert geocrumb.encode(fast, fast, 25) == geocrumb.encode(slow, slow, 25), fast


def test_lone_surrogate_is_a_key_error():
    with pytest.raises(KeyError) as caught:
        geocrumb.decode("e\ud800")
    assert caught.value.args == ("\ud800",)


@pytest.mark.skipif(not hasattr(signal, "setitimer"), reason="no interval timer on Windows")
def test_a_huge_precision_can_be_interrupted():
    def interrupt(_signal, _frame):
        raise KeyboardInterrupt

    before = signal.signal(signal.SIGALRM, interrupt)
    signal.setitimer(signal.ITIMER_REAL, 0.1)
    try:
        with pytest.raises(KeyboardInterrupt):
            geocrumb.encode(1.0, 2.0, sys.maxsize)
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, before)
