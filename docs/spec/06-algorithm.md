# The geohash algorithm (public description) and how geohash2 relates to it

## Published algorithm, in my own words

Sources: Wikipedia, "Geohash" (https://en.wikipedia.org/wiki/Geohash, read 2026-12-25), and the
geohash2 README's history note. geohash.org itself was **not** usable: on 2026-12-25 it answered
with a 301 redirect to an unrelated third-party domain, which was not followed.

- **Origin.** Gustavo Niemeyer devised the geohash in 2008 and put it in the public domain.
  Wikipedia notes that G. M. Morton described the underlying interleaving idea (a Z-order /
  Morton code) in 1966. The geohash2 README also credits Niemeyer and the Wikipedia article as
  the published source, and names Leonard Norrgard as author of that implementation.
- **Alphabet.** A base-32 alphabet called "32ghs": the digits `0`–`9` followed by the lower-case
  letters without `a`, `i`, `l` and `o`, which gives `0123456789bcdefghjkmnpqrstuvwxyz`. Each
  character carries 5 bits, most significant first.
- **Interleaving.** Read the bits of the whole string left to right. Bits at even positions
  (0, 2, 4, …) refine longitude; bits at odd positions refine latitude. So **longitude comes
  first**, and a string of length L has ceil(5L/2) longitude bits and floor(5L/2) latitude bits
  (Wikipedia's table: length 1 has 2 latitude bits and 3 longitude bits, length 5 has 12 and 13).
- **Bisection.** Latitude starts as [-90, 90] and longitude as [-180, 180]. Each bit on an axis
  splits that axis's current interval in half. A 1 keeps the upper half and a 0 keeps the lower
  half. Encoding does the reverse: for each bit, test whether the coordinate lies in the upper
  half.
- **Decoding.** The cell is the final pair of intervals. The usual reported point is the cell
  centre, and the maximum error is half the interval width (Wikipedia's example: a 12-bit
  latitude code decodes to about 42.605 ± 0.022).
- **Properties.** Nearby points often share prefixes, and a longer string means a smaller cell.
  Each character shrinks the cell by a factor of 32 in area. Points close to each other but on
  opposite sides of a major split (the equator, the prime meridian, the antimeridian) can have
  completely different strings.

## How geohash2 1.1 relates to it (confirmed by experiment)

| Aspect | geohash2 behaviour | Evidence |
|---|---|---|
| Alphabet | exactly 32ghs, lower case only; no case folding on decode | `geohash2.geohash.__base32`, `__decodemap`; `decode('E')` → `KeyError('E')` |
| Interleave order | longitude first, continuing across characters | the model in `01` and `03` matched 1.43 M decode and 40 k encode cases |
| Split test when encoding | coordinate **strictly greater** than the midpoint → 1. A point exactly on a split goes to the **lower** cell. | `encode(0, 0)` = `7zzz…`; using `>=` mismatched 53% of cases |
| Range handling | no validation and no clamping: values outside the range saturate to all-1 or all-0 bits, NaN gives all 0 | `encode(1000, 1000)` = `zzzz…`, `encode(nan, 0)` = `5bpb…` |
| Arithmetic | IEEE binary64 throughout; midpoint (lo+hi)/2; no exact-rational arithmetic, except that encode compares Decimal, Fraction and int inputs exactly | long-tail patterns such as `…mguxbpbpbp…` |
| Point returned by `decode_exactly` | the **centre** of the final binary64 intervals, (lo+hi)/2 | `ezs42` → 42.60498046875, matching Wikipedia's 42.605 |
| Error margins returned | half the cell size per axis, 90·2^-latbits and 180·2^-lonbits, obtained by repeated binary64 halving (not recomputed from the endpoints), so they keep shrinking even after the centre stops changing, until they underflow to 0.0 at length 433 | `decode_exactly('0'*50)` gives error 2.1e-36 with centre exactly -90.0 |
| `decode` | the same centre, printed with only the digits the cell's precision supports: d = max(1, round(-log10(err))) - 1 fractional digits, correctly rounded, trailing zeros stripped (the point is kept) | `04-decode-strings.md` |
| Lengths | no limit for encode; decode_exactly any length; decode fails from length 433 on (zero error) | `02`, `03` |

Outside the published algorithm, geohash2 offers **no** neighbours, adjacency, bounding-box or
validation functions. Its whole surface is `encode`, `decode` and `decode_exactly`.
