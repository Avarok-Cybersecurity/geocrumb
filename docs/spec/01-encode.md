# `encode(latitude, longitude, precision=12)`

## Signature

`inspect.signature` gives `(latitude, longitude, precision=12)`. All three parameters are ordinary
positional-or-keyword parameters. `precision` defaults to the int `12`. There are no `*args` or
`**kwargs`.

CPython's standard argument errors (`TypeError`, recorded on 3.9 to 3.15, identical on all):

| Call | Message |
|---|---|
| `encode()` | `encode() missing 2 required positional arguments: 'latitude' and 'longitude'` |
| `encode(1.0)` | `encode() missing 1 required positional argument: 'longitude'` |
| `encode(1, 2, 3, 4)` | `encode() takes from 2 to 3 positional arguments but 4 were given` |
| `encode(1, 2, prec=3)` | `encode() got an unexpected keyword argument 'prec'` |
| `encode(1, 2, 3, precision=4)` | `encode() got multiple values for argument 'precision'` |
| `encode(1, latitude=2)` | `encode() got multiple values for argument 'latitude'` |

Keyword use works: `encode(latitude=42.6, longitude=-5.6, precision=7)` gives `'ezs42e4'`.

## Return value

Always a `str` (exact type `str`) of lower-case alphabet characters
`0123456789bcdefghjkmnpqrstuvwxyz`. Its length is described under "Output length" below.

## Bit generation (validated)

Observed behaviour, which matches the published algorithm (see `06-algorithm.md`):

1. Two intervals are kept as IEEE-754 binary64 values: latitude `[-90.0, 90.0]` and longitude
   `[-180.0, 180.0]`.
2. Bits are generated alternately, **longitude first**. Each bit works on one axis. The midpoint
   is `(lo + hi) / 2` in binary64; `lo + (hi - lo) / 2` was indistinguishable in testing. The bit
   is **1 if `value > midpoint` (strict greater-than)**, and then `lo` becomes the midpoint.
   Otherwise the bit is 0 and `hi` becomes the midpoint.
3. Every 5 bits, most significant first, form one alphabet index, i.e. one output character. The
   alternation runs on across character boundaries: bit k overall belongs to longitude when k is
   even, counting from 0.
4. Bits continue with no upper limit. Once the binary64 intervals stop shrinking, which happens
   after roughly 52 to 60 bits per axis, the comparison keeps giving the same answer. For example
   the tail of `encode(42.6, -5.6, 100)` is `…mguxbpbpbp…bp`: latitude bits all 1, longitude bits
   all 0. A clone must use the same binary64 arithmetic, with no extended precision or fused
   operations, so that these long tails match.

Consequences, all confirmed:

- Ties go **down**. A value exactly on a midpoint gives bit 0. So `encode(0, 0)` is
  `'7zzzzzzzzzzz'`, not `s000…`, and `encode(22.5, x)` takes the lower half at the 22.5 split.
- Out-of-range values are **not** rejected or clamped by a check. They simply compare as above.
  Latitude ≥ 90 or longitude ≥ 180 gives all 1-bits on that axis, so `encode(90, 180)` is
  `'zzzzzzzzzzzz'`. Latitude ≤ -90 or longitude ≤ -180 gives all 0-bits, so `encode(-90, -180)`
  is `'000000000000'`. The same holds for 1000, 1e308, ±inf, `10**400` and so on.
- `NaN` compares false every time, so all its bits are 0, exactly as for `-inf`:
  `encode(nan, 0)` is `'5bpbpbpbpbpb'` and `encode(0, nan)` is `'2pbpbpbpbpbp'`.
- `-0.0` behaves as `0.0`, because `-0.0 > 0.0` is false.
- Tiny positive values (`5e-324`, `1e-300`) are `> 0.0` and take the upper half at the first
  split, so `encode(1e-300, 1e-300)` is `'s00000000000'`. Tiny negative values behave like zero,
  giving `'7zzzzzzzzzzz'`.

Validation: an independent model following rules 1 to 4 was compared with the real `encode` on
40,000 random cases (`validate_random.py`, seeds 1 to 4). Latitude and longitude were drawn from
uniform(-200, 200), special values (±0, ±90, ±180, ±22.5, nan, ±inf), random bit patterns
(including NaNs with payloads, subnormals and huge magnitudes), subnormal multiples, small
integers and values near zero. Precision was 0 to 13, 0 to 30, or 0 to 1200. All 40,000 matched.
Negative control: the same model using `>=` instead of `>` disagreed on 10,538 of 20,000 cases.

## Accepted input types for `latitude` and `longitude`

The only operation applied to each coordinate is the Python comparison **`coordinate >
midpoint`**, with the coordinate on the left and a Python `float` midpoint on the right, followed
by a truth test of the result. No arithmetic or conversion is applied. Therefore:

| Input | Behaviour |
|---|---|
| `float`, `int`, `bool` | work; `True`/`False` act as 1/0 |
| arbitrarily large `int` (`10**400`) | works and compares exactly (no OverflowError). `2**53+1` compares exactly. |
| `decimal.Decimal` | works with **exact** Decimal-versus-float comparison. `Decimal('22.5000000000000000000001')` takes the upper half at the 22.5 split (`'euh00840n812'` as latitude with longitude -5.6), where `Decimal('22.5')` gives `'egupbxfpyxcr'`. Converting to float first would be wrong. |
| `Decimal('NaN')` | raises `decimal.InvalidOperation`; `str(e)` is `"[<class 'decimal.InvalidOperation'>]"` (Decimal's ordering-comparison signal) |
| `Decimal('Infinity')`, `Decimal('-0')` | like ±inf and 0 |
| `fractions.Fraction` | works and compares exactly |
| numpy `float64`, `float32`, `int64`, 0-d arrays | work through numpy's own comparison. A float32 compares by its exact float32 value: `encode(np.float32(42.6), -5.6)` is `'ezs42e44ywcm'`, not the float64 result. |
| numpy array with more than one element | `ValueError`, numpy's message: `The truth value of an array with more than one element is ambiguous. Use a.any() or a.all()` |
| `str`, `None`, `list`, `tuple`, `bytes`, `complex`, … | `TypeError` with CPython's comparison message, e.g. `'>' not supported between instances of 'str' and 'float'`, `… of 'NoneType' and 'float'`, `… of 'complex' and 'float'` |

To be faithful for types other than float and int, a clone must fall back to Python's rich
comparison (`value > float_mid`) and truthiness, one comparison per bit. A fast path for exact
`float`, `int` and `bool` is safe if it reproduces exact comparison. An int beyond binary64 range
must not be converted to float, because that would raise OverflowError where the original does
not.

### Order of evaluation, and laziness of type errors

- Type errors on coordinates are raised **lazily**, at the first comparison that involves the bad
  coordinate. With precision 0 (or any precision ≤ 0, or NaN) no comparison happens and nothing
  is raised: `encode('x', 0.0, 0)` returns `''`.
- Longitude is compared first (bit 0), latitude second. So `encode('x', None)` reports
  `'NoneType'` (the longitude), and `encode(None, 'x')` reports `'str'`.
- The precision check (next section) happens before any comparison, so
  `encode('x', 0.0, None)` raises the precision error, not the coordinate error.
- Because comparisons happen one per bit, an object whose comparison fails only for some
  midpoints would fail at that bit. No such case is known for standard types.

## Output length, and the `precision` argument

Observed rule: characters are produced one at a time. Before each character, including before
the first, the Python comparison **`n < precision`** is evaluated, where `n` is the number of
characters produced so far (a Python `int`, on the left). Production stops as soon as it is
false. So:

| `precision` | Output length |
|---|---|
| int `p` ≥ 0 | `p` (no upper limit; 1000 gives 1000 characters) |
| int ≤ 0 (including `-10**20`) | 0, i.e. `''` |
| `True` / `False` | 1 / 0 |
| float `p` > 0 | `ceil(p)` (2.5 → 3, 11.999 → 12, 12.0001 → 13, 1e-300 → 1, 0.5 → 1) |
| float ≤ 0, `-inf`, `nan` | 0 |
| `+inf` (float, or `Decimal('Infinity')`) | **never returns**: the loop never ends and memory grows until killed. This was observed with a 5 s timeout. Not in the golden file. |
| `Decimal`, `Fraction`, numpy ints and floats | as their numeric value (`Decimal('4.2')` → 5, `Fraction(7,2)` → 4, `np.float64(3.5)` → 4) |
| `Decimal('NaN')` | `decimal.InvalidOperation`, message `[<class 'decimal.InvalidOperation'>]` |
| `None`, `str`, `list`, `tuple` | `TypeError: '<' not supported between instances of 'int' and 'NoneType'` (or `'str'`, `'list'`, `'tuple'`). Note the operator `<` and the order `'int' and X`. |

Precision is never converted to int and never validated.

## Precision, cell size, determinism

`encode` is a pure function: there is no state, cache, locale or environment dependence, and
results are the same on all seven Python versions. Round trip: for every hash `h` of length
1 to 20, re-encoding the centre given by `decode_exactly(h)` at the same length returns `h` in
every one of 2,000 random trials per length. From length 21 on this fails more and more often (length 21: 154 of 2,000;
length 22: 1,522 of 2,000; length ≥ 25: always), because the binary64 centre can no longer be
represented. This property of the original must be preserved, not fixed.
