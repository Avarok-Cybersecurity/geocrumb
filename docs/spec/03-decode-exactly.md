# `decode_exactly(geohash)`

## Signature

`(geohash)`: one positional-or-keyword parameter `geohash`, with no default. The argument errors
are as for `decode`, with the name `decode_exactly`:

- `decode_exactly() missing 1 required positional argument: 'geohash'`
- `decode_exactly() takes 1 positional argument but 2 were given`
- `decode_exactly() got an unexpected keyword argument 'x'`

## Return value

A **4-tuple of `float`**: `(lat, lon, lat_err, lon_err)`. These are the centre of the cell and
the half-height and half-width of the cell, in degrees. Both errors are positive, or `0.0` once
they underflow.

## Input handling and errors

Identical to `decode` (see `02-decode.md`): the argument is iterated, items are looked up in the
32-character lower-case table, and errors are `KeyError(item)`, `TypeError('… object is not
iterable')` or the version-dependent unhashable `TypeError`. `decode_exactly` **never** raises
the zero-error `ValueError`. For length ≥ 433 it returns `0.0` error margins, e.g.
`decode_exactly('0'*500)` → `(-90.0, -180.0, 0.0, 0.0)`.

## Exact numeric rule (validated bit-for-bit)

All arithmetic is IEEE-754 binary64 with round-to-nearest-even:

1. Start with the latitude interval `[-90.0, 90.0]`, the longitude interval `[-180.0, 180.0]`,
   `lat_err = 90.0` and `lon_err = 180.0`.
2. Walk the bits of the input: 5 per character, most significant first, using the character's
   alphabet index. Bits alternate between axes, **longitude first**, and the alternation runs on
   across characters. For each bit on an axis:
   - halve that axis's error (`err = err / 2`);
   - compute the midpoint `(lo + hi) / 2`. A bit of 1 sets `lo` to the midpoint; a bit of 0 sets
     `hi` to the midpoint.
3. The returned centre for each axis is `(lo + hi) / 2` of the final interval. The returned
   errors are the halved values from step 2. They are **not** `(hi - lo) / 2`, which would differ
   once the interval endpoints stop being representable; see the length-50 example below.

Thus after `b` bits on an axis the error is 90·2^-b (latitude) or 180·2^-b (longitude), computed
by repeated halving. That gives the exact dyadic value down to the subnormal range; at the very
bottom, halving rounds and then reaches `0.0`. For a hash of length L, longitude has
`ceil(5L/2)` bits and latitude `floor(5L/2)` bits. Error values for every bit count are listed in
`decimals-by-error-level.tsv` (column `error_repr`).

Validation: a model built from these rules was compared with the real `decode_exactly`, using
`repr` equality of the whole tuple (so `-0.0`, the last ulp and subnormals are all checked), on:

- every string of length 0 to 4: **1,082,401** inputs, 0 mismatches;
- 240,000 random strings of length 1 to 24, 2,500 random strings of length 25 to 440 and 2,500
  structured extreme strings (runs of `0`, `z`, `b`, `p` and so on, up to length 440):
  0 mismatches;
- 99,510 adversarial inputs (encoded near-boundary points, poles and the antimeridian at lengths
  1 to 39, and centres near rounding ties): 0 mismatches.

Negative control: replacing the step-3 centre with `lo + err` disagreed in 563 of 20,000 random
inputs (lengths 1 to 60), so the midpoint formula is pinned down. Using `lo + (hi - lo)/2` as the
midpoint was **indistinguishable** in 20,000 inputs, so either form is acceptable.

## Examples

| Input | Result |
|---|---|
| `''` | `(0.0, 0.0, 90.0, 180.0)` |
| `'e'` | `(22.5, -22.5, 22.5, 22.5)` |
| `'0'` | `(-67.5, -157.5, 22.5, 22.5)` |
| `'ezs42'` | `(42.60498046875, -5.60302734375, 0.02197265625, 0.02197265625)` |
| `'zzzzzzzzzzzz'` | `(89.99999991618097, 179.99999983236194, 8.381903171539307e-08, 1.6763806343078613e-07)` |
| `'7zzzzzzzzzzz'` | `(-8.381903171539307e-08, -1.6763806343078613e-07, 8.381903171539307e-08, 1.6763806343078613e-07)` |
| `'0'*50` | `(-90.0, -180.0, 2.1158898314801175e-36, 4.231779662960235e-36)`: the centre has collapsed onto the binary64 endpoint while the error keeps shrinking |
| `'s'*30` | `(26.12903225806452, 29.032258064516128, 2.3822801641527197e-21, 4.7645603283054394e-21)` |
| `'0'*432` | `(-90.0, -180.0, 1e-323, 1.5e-323)` |
| `'7'*433` | `(-26.12903225806452, -29.032258064516128, 0.0, 0.0)` |
| `['e', 'z']` | `(42.1875, -5.625, 2.8125, 5.625)` |
