# 03 Speed

## The mechanism

A 12-character geohash has 60 bits. Bisection in Python evaluates two or three float operations
and several interpreter steps for each of them. geocrumb does a constant amount of work instead:

1. **Quantise.** The index of the cell is `(value + limit) / cell size`, truncated.
2. **Interleave.** Five mask-and-shift steps spread each 30-bit index over the even bits of a
   64-bit word.
3. **Slice.** Twelve 5-bit slices index the alphabet.

Decoding runs the same steps backwards. What remains is mostly the cost of a Python call and of
creating the result objects. The prediction before building was at least 40 times faster per call.

## Why the shortcuts are exact

**Quantising.** `value + limit` rounds, so the index can be one cell off near an edge. The edges
themselves are exact: each is an integer multiple of `45 / 2^28`, or of twice that for longitude,
which fits 53 bits. Two comparisons with the exact edges correct the index, with the rule that an
edge belongs to the lower cell.

**Centres.** For the same reason `(2 * index + 1) * error - limit` is computed without rounding, so
it equals what bisection reaches.

**Text.** The centre is a fraction with a power-of-two denominator. Scaled by at most 10^6 it fits
64 bits, so one shift gives the digits and the exact remainder, and ties to even follow from
comparing that remainder with one half.

**`Decimal`, `Fraction` and `numpy.float64`.** Only comparisons with floats matter. If the value
rounds to the float `f` and lies above it, it is greater than exactly the floats that the next
float after `f` is greater than. Otherwise it is greater than exactly the floats `f` is greater
than. So one comparison in Python replaces 60.

## Where the gain is smaller

- Geohashes longer than 12 characters use bisection, in Rust.
- `Decimal` and `Fraction` coordinates pay for two conversions and two comparisons in Python.
- Other types, such as `numpy.float32`, are compared by Python for every bit.
