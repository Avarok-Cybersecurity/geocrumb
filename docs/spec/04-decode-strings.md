# The strings `decode` returns (the critical rule)

`decode(h)` returns `(lat_str, lon_str)`. Each string is produced **independently per axis** from
two binary64 numbers, both exactly as `decode_exactly(h)` returns them (see `03`):

- `c`: the centre for that axis (`lat` or `lon`);
- `e`: the error for that axis (`lat_err` or `lon_err`).

## The rule

For each axis:

1. **Zero error.** If `e == 0.0`, raise `ValueError`. The message is `math domain error` on
   CPython ≤ 3.13 and `expected a positive input, got 0.0` on CPython ≥ 3.14. This happens for
   every input of length ≥ 433 and never below. Both axes' errors become zero at the same length, so which
   axis triggers the error cannot be observed and does not matter.

2. **Decimal count.** Let `t = -log10(e)`, computed in binary64. Let `r` be `t` rounded to the
   nearest integer (half to even, though see below). The number of fractional digits is

   `d = max(1, r) - 1`

   so `d = r - 1` when `r ≥ 1`, and `d = 0` otherwise. Informally, one decimal fewer than the
   order of magnitude of the error, never negative.

   *Robustness:* over all 1,082 possible non-zero error values (90·2^-n for n = 0 to 1081,
   obtained by repeated binary64 halving), `t` is never closer than **0.000835** to a half-integer
   (worst case n = 636, t = 189.50083…). So any `log10` accurate to well under 1e-4 gives the
   same `d`, and the choice of half-even or half-up rounding never matters. The complete mapping
   from n (number of halvings, i.e. bits on that axis, +1 for longitude, whose error starts at
   180 = 90·2^1) to `d` is in `decimals-by-error-level.tsv`. An implementation may use that table
   instead of computing `log10`. In that file, latitude with b bits is row n = b; longitude with
   b bits is row n = b - 1.

3. **Fixed-point formatting.** Write the **exact** binary value of `c` as a plain decimal with
   exactly `d` digits after the decimal point, **correctly rounded** from the exact binary
   expansion, not from a 17-significant-digit shortest repr. Exact ties round half to even.
   - With `d = 0` there is **no decimal point**: `22.5` → `22`, `67.5` → `68`, `-22.5` → `-22`,
     `112.5` → `112`, `157.5` → `158`, `-157.5` → `-158`.
   - A negative `c` always keeps its `-` sign, even when the rounded digits are all zero:
     `-0.087890625` with `d = 0` → `-0`, and `-8.38e-08` with `d = 6` → `-0.000000` (step 4 then
     makes it `-0.`).
   - There is never an exponent, never a leading `+`, and the integer part is always at least
     one digit (`0.1`, never `.1`).
   - `d` can be large (up to 322). The output then shows the exact binary expansion followed by
     zeros, which step 4 removes. For example, length 100 gives
     `'42.6042977751582156997756101191043853759765625'`. Every finite binary64 has a terminating
     decimal expansion, so the digits are exact.
   - Exact ties happen only when `d = 0` and `c` has fractional part exactly .5. This occurs
     only for cells with error 22.5, i.e. length-1 hashes. Every length-1 hash is in the golden
     file.

4. **Trailing-zero removal, only when `d > 0`.** Remove all trailing `0` characters. If every
   fractional digit is removed, the `.` **stays**: `90.000000` → `90.`, `-0.000000` → `-0.`,
   `42.600000` → `42.6`. When `d = 0` nothing is removed: `-70` stays `-70`, `0` stays `0`,
   `-180` stays `-180`. Zeros in the integer part are never removed.

## Worked examples

| Input | `decode_exactly` (c, e per axis) | d (lat, lon) | Result |
|---|---|---|---|
| `''` | lat (0.0, 90.0), lon (0.0, 180.0) | 0, 0 | `('0', '0')` |
| `'e'` | (22.5, 22.5), (-22.5, 22.5) | 0, 0 | `('22', '-22')` (ties to even) |
| `'05'` | (-70.3125, 2.8125), (-174.375, 5.625) | 0, 0 | `('-70', '-174')` (no stripping at d = 0) |
| `'8000'` | (0.087890625, …), (-179.82421875, …) | 0, 0 | `('0', '-180')` |
| `'7zzz'` | (-0.087890625, 0.087890625), (-0.17578125, 0.17578125) | 0, 0 | `('-0', '-0')` |
| `'ezs42'` | (42.60498046875, 0.02197265625), (-5.60302734375, 0.02197265625) | 1, 1 | `('42.6', '-5.6')` |
| `'5hk2q'` | (-66.02783203125, 0.0219…), (-38.73779296875, 0.0219…) | 1, 1 | `('-66.', '-38.7')` |
| `'s0000'` | (0.02197265625, …), (0.02197265625, …) | 1, 1 | `('0.', '0.')` |
| `'dr5regw3pp'` | (40.71279734373093, 2.68e-06), (-74.00600373744965, 5.36e-06) | 5, 4 | `('40.7128', '-74.006')` |
| `'zzzzzzzzzzzz'` | (89.99999991618097, 8.38e-08), (179.99999983236194, 1.68e-07) | 6, 6 | `('90.', '180.')` (carry, then strip) |
| `'7zzzzzzzzzzz'` | (-8.38e-08, …), (-1.68e-07, …) | 6, 6 | `('-0.', '-0.')` |
| `'kpbpbpbpbpbp'` | (-8.38e-08, …), (1.68e-07, …) | 6, 6 | `('-0.', '0.')` |
| `'s'*30` | (26.12903225806452, 2.38e-21), (29.032258064516128, 4.76e-21) | 20, 19 | `('26.12903225806451956714', '29.0322580645161281154')` |
| `'0'*432` | (-90.0, 1e-323), (-180.0, 1.5e-323) | 322, 322 | `('-90.', '-180.')` |
| `'0'*433` | errors are 0.0 | n/a | `ValueError` |

## Decimal count by geohash length (lengths 0 to 30, plus selected longer lengths)

Longitude bits = ceil(5L/2), latitude bits = floor(5L/2). The "example" column decodes prefixes
of the repeating string `ezs42e44yx9675pdcpwdmguxbpbpbp…`.

| L | lat bits | lon bits | lat err | lon err | lat d | lon d | example | decode |
|---|---|---|---|---|---|---|---|---|
| 0 | 0 | 0 | 90.0 | 180.0 | 0 | 0 | (empty) | ('0', '0') |
| 1 | 2 | 3 | 22.5 | 22.5 | 0 | 0 | e | ('22', '-22') |
| 2 | 5 | 5 | 2.8125 | 5.625 | 0 | 0 | ez | ('42', '-6') |
| 3 | 7 | 8 | 0.703125 | 0.703125 | 0 | 0 | ezs | ('43', '-5') |
| 4 | 10 | 10 | 0.087890625 | 0.17578125 | 0 | 0 | ezs4 | ('43', '-5') |
| 5 | 12 | 13 | 0.02197265625 | 0.02197265625 | 1 | 1 | ezs42 | ('42.6', '-5.6') |
| 6 | 15 | 15 | 0.00274658203125 | 0.0054931640625 | 2 | 1 | ezs42e | ('42.6', '-5.6') |
| 7 | 17 | 18 | 0.0006866455078125 | 0.0006866455078125 | 2 | 2 | ezs42e4 | ('42.6', '-5.6') |
| 8 | 20 | 20 | 8.58306884765625e-05 | 0.000171661376953125 | 3 | 3 | ezs42e44 | ('42.6', '-5.6') |
| 9 | 22 | 23 | 2.1457672119140625e-05 | 2.1457672119140625e-05 | 4 | 4 | ezs42e44y | ('42.6', '-5.6') |
| 10 | 25 | 25 | 2.682209014892578e-06 | 5.364418029785156e-06 | 5 | 4 | ezs42e44yx | ('42.6', '-5.6') |
| 11 | 27 | 28 | 6.705522537231445e-07 | 6.705522537231445e-07 | 5 | 5 | ezs42e44yx9 | ('42.6', '-5.6') |
| 12 | 30 | 30 | 8.381903171539307e-08 | 1.6763806343078613e-07 | 6 | 6 | ezs42e44yx96 | ('42.6', '-5.6') |
| 13 | 32 | 33 | 2.0954757928848267e-08 | 2.0954757928848267e-08 | 7 | 7 | ezs42e44yx967 | ('42.6', '-5.6') |
| 14 | 35 | 35 | 2.6193447411060333e-09 | 5.238689482212067e-09 | 8 | 7 | ezs42e44yx9675 | ('42.6', '-5.6') |
| 15 | 37 | 38 | 6.548361852765083e-10 | 6.548361852765083e-10 | 8 | 8 | ezs42e44yx9675p | ('42.6', '-5.6') |
| 16 | 40 | 40 | 8.185452315956354e-11 | 1.6370904631912708e-10 | 9 | 9 | ezs42e44yx9675pd | ('42.6', '-5.6') |
| 17 | 42 | 43 | 2.0463630789890885e-11 | 2.0463630789890885e-11 | 10 | 10 | ezs42e44yx9675pdc | ('42.6', '-5.6') |
| 18 | 45 | 45 | 2.5579538487363607e-12 | 5.115907697472721e-12 | 11 | 10 | ezs42e44yx9675pdcp | ('42.6', '-5.6') |
| 19 | 47 | 48 | 6.394884621840902e-13 | 6.394884621840902e-13 | 11 | 11 | ezs42e44yx9675pdcpw | ('42.6', '-5.6') |
| 20 | 50 | 50 | 7.993605777301127e-14 | 1.5987211554602254e-13 | 12 | 12 | ezs42e44yx9675pdcpwd | ('42.6', '-5.6') |
| 21 | 52 | 53 | 1.9984014443252818e-14 | 1.9984014443252818e-14 | 13 | 13 | ezs42e44yx9675pdcpwdm | ('42.6', '-5.6') |
| 22 | 55 | 55 | 2.4980018054066022e-15 | 4.9960036108132044e-15 | 14 | 13 | ezs42e44yx9675pdcpwdmg | ('42.59999999999999', '-5.6') |
| 23 | 57 | 58 | 6.245004513516506e-16 | 6.245004513516506e-16 | 14 | 14 | ezs42e44yx9675pdcpwdmgu | ('42.59999999999999', '-5.6') |
| 24 | 60 | 60 | 7.806255641895632e-17 | 1.5612511283791264e-16 | 15 | 15 | ezs42e44yx9675pdcpwdmgux | ('42.599999999999994', '-5.6') |
| 25 | 62 | 63 | 1.951563910473908e-17 | 1.951563910473908e-17 | 16 | 16 | ezs42e44yx9675pdcpwdmguxb | ('42.5999999999999943', '-5.5999999999999996') |
| 26 | 65 | 65 | 2.439454888092385e-18 | 4.87890977618477e-18 | 17 | 16 | ezs42e44yx9675pdcpwdmguxbp | ('42.59999999999999432', '-5.5999999999999996') |
| 27 | 67 | 68 | 6.098637220230962e-19 | 6.098637220230962e-19 | 17 | 17 | ezs42e44yx9675pdcpwdmguxbpb | ('42.59999999999999432', '-5.59999999999999964') |
| 28 | 70 | 70 | 7.623296525288703e-20 | 1.5246593050577406e-19 | 18 | 18 | ezs42e44yx9675pdcpwdmguxbpbp | ('42.599999999999994316', '-5.599999999999999645') |
| 29 | 72 | 73 | 1.9058241313221758e-20 | 1.9058241313221758e-20 | 19 | 19 | ezs42e44yx9675pdcpwdmguxbpbpb | ('42.5999999999999943157', '-5.5999999999999996447') |
| 30 | 75 | 75 | 2.3822801641527197e-21 | 4.7645603283054394e-21 | 20 | 19 | ezs42e44yx9675pdcpwdmguxbpbpbp | ('42.59999999999999431566', '-5.5999999999999996447') |
| 40 | 100 | 100 | 7.099748146989106e-29 | 1.4199496293978212e-28 | 27 | 27 | | |
| 50 | 125 | 125 | 2.1158898314801175e-36 | 4.231779662960235e-36 | 35 | 34 | | |
| 100 | 250 | 250 | 4.9744330877344e-74 | 9.9488661754688e-74 | 72 | 72 | | |
| 200 | 500 | 500 | 2.749442727149644e-149 | 5.498885454299288e-149 | 148 | 147 | | |
| 400 | 1000 | 1000 | 8.39937256652897e-300 | 1.679874513305794e-299 | 298 | 298 | | |
| 432 | 1080 | 1080 | 1e-323 | 1.5e-323 | 322 | 322 | | |
| ≥ 433 | ≥ 1082 | ≥ 1083 | 0.0 | 0.0 | n/a | n/a | | ValueError |

Note the step at length 22: the binary64 centre of a long hash no longer rounds back to the short
decimal the user typed. `decode` exposes this, and a clone must reproduce it.

## Validation

The rule above (steps 1 to 4, applied to `decode_exactly`'s outputs) was implemented
independently in the lab and compared for string equality of the whole tuple, or for exception
type and message, with the real `decode` on CPython 3.13.3:

| Set | Inputs | Agreement |
|---|---|---|
| exhaustive, every string of length 0 to 4 (covers every d = 0 case, all exact ties, `-0`, integers ending in 0) | 1,082,401 | 1,082,401 (100%) |
| random, lengths 1 to 24 (10,000 per length; 4 seeds × 2,500) | 240,000 | 240,000 (100%) |
| random, lengths 25 to 440 (includes ValueError lengths) | 2,500 | 2,500 (100%) |
| structured extremes (one alphabet character from `0zbp7kseg5uh2r8x` followed by a run of one character, lengths 1 to 440: poles, antimeridian, equator, prime meridian) | 2,500 | 2,500 (100%) |
| adversarial: points placed on decimal rounding boundaries k/10 + 5·10^-(d+1) (perturbed ±1e-15 and ±1e-12 relative), encoded at every length 1 to 24, then decoded (36,000); pole, antimeridian and zero grids at lengths 1 to 39 (3,510); random hashes whose centre lies within 1e-4 of a rounding tie at its d (60,000 searched; 5,019 near-tie centres seen) | 99,510 | 99,510 (100%) |
| **total** | **1,426,911** | **1,426,911 (100%)**, no residual cases |

In addition, every `decode` case in `golden.jsonl` (14,831 of them, including 1,500 selected
because a centre lies within 2e-3 of a rounding tie) gave identical strings on CPython 3.9, 3.10,
3.11, 3.12, 3.13, 3.14 and 3.15.

The tools are `validate_exhaustive.py`, `validate_random.py` (seeds 1 to 4) and
`validate_adv.py` (seed 99), all in the spec author's lab. They are not shipped, because they are
dirty-side artefacts; the golden file carries the evidence.

## Implementation notes for the clean side (behavioural, not prescriptive)

- The formatting step needs exact correctly-rounded fixed-point formatting of a binary64 with up
  to 322 fractional digits. Check your formatter against the golden cases at lengths 1 (ties),
  22 to 30 (long expansions) and 100 to 432 (very long expansions).
- `d` is a function of each axis's error, and so of that axis's bit count and of the hash length
  only, never of the characters. Latitude and longitude can differ by one (lengths 6, 10, 14,
  18, 22, 26, 30, 50, 200 and so on), so compute it per axis.
