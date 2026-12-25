# 01 Interface

geohash2 1.1 has three functions, and geocrumb has the same three:

- `encode(latitude, longitude, precision=12)` returns a geohash as a string.
- `decode(geohash)` returns latitude and longitude as decimal **strings**, rounded to the digits
  that the size of the cell supports.
- `decode_exactly(geohash)` returns the centre of the cell and the distance to its edges, as four
  floats.

The specification in `docs/spec/` was written by a separate author from black-box observation of
the installed package. It fixes what a caller can observe: signatures, results, types, exceptions
and their messages, and the order in which they appear.

## The parts that need care

- **Decimal strings.** The number of digits is one fewer than the order of magnitude of the cell's
  error, and never negative. The centre is rounded from its exact binary value with ties to even.
  When there is a decimal point, trailing zeros go but the point stays, so a pole decodes to
  `'90.'`, and a tiny negative centre to `'-0.'`.
- **Ties at cell edges.** A value equal to a midpoint takes the lower half. Many geohash libraries
  do the opposite, so `encode(0, 0)` is `'7zzzzzzzzzzz'` here and `'s00000000000'` elsewhere.
- **Duck typing.** Any object that compares with a float works as a coordinate, and any iterable of
  characters decodes.

## What differs

An infinite `precision` never returns in geohash2. geocrumb raises `OverflowError` instead. The
remaining differences follow from being a compiled extension and are listed in
[COMPAT.md](../COMPAT.md).

geocrumb adds no functions. There is no batch API, because geohash2 has none.
