# Announcing geocrumb 0.1.0

geocrumb is a drop-in replacement for the Python package geohash2 1.1. On a GitHub-hosted runner it
encodes a point to a 12-character geohash in 122 ns, 84.6× faster than geohash2, and it returns the
same strings and raises the same exceptions. It is written in Rust, needs no other package and is
licensed MIT OR Apache-2.0.

By [Thomas Braun](https://thomaspbraun.com), founder of Avarok Cybersecurity and creator of the
Citadel Protocol. Published 25 December 2026.

## What does geocrumb do?

A geohash is a short string that names a rectangle on the globe. Nearby places usually share a
prefix, which makes geohashes useful as database keys and for grouping points. geocrumb has the
three functions of geohash2:

```python
import geocrumb

geocrumb.encode(42.6, -5.6)        # 'ezs42e44yx96'
geocrumb.decode("ezs42")           # ('42.6', '-5.6')
geocrumb.decode_exactly("ezs42")   # (42.60498046875, -5.60302734375, 0.02197265625, 0.02197265625)
```

## How do I migrate from geohash2?

Change one import. The package is named `geocrumb` on PyPI (`pip install geocrumb`).

```diff
- import geohash2
+ import geocrumb as geohash2
```

## How much faster is geocrumb than geohash2?

| one call | geocrumb 0.1.0 | geohash2 1.1 | speed-up |
|---|---:|---:|---:|
| `encode(lat, lon)`, 12 characters | 122 ns | 10.3 µs | 84.6× |
| `encode(lat, lon, 5)` | 118 ns | 4.34 µs | 36.9× |
| `decode(h)`, 12 characters, to text | 334 ns | 10.6 µs | 31.7× |
| `decode_exactly(h)`, 12 characters | 308 ns | 9.29 µs | 30.2× |
| `encode` of two `Decimal`s | 2.94 µs | 34.2 µs | 11.6× |

These are medians of five processes with 100,000 calls each, on a shared virtual machine with 4 vCPUs
(AMD EPYC 9V74) and Python 3.13. The [benchmark notes](design/05-bench.md) have every workload, two
other libraries and the raw data.

## Where does the speed come from?

geohash2 finds each bit with a comparison in Python, 60 of them for 12 characters. geocrumb computes
the cell of each coordinate with one division, corrects it against the exact cell edges, and
interleaves the bits of the two results with integer operations. The
[speed chapter](design/03-speed.md) explains why this gives exactly the same answer.

## How do I know the results are the same?

geohash2 has no test suite, so geocrumb records its behaviour instead. The test suite replays 30,301
recorded calls, including errors and their messages, and CI compares 60,000 random calls with an
installed geohash2. The code was written from a specification of observable behaviour, without
opening geohash2's source.

## What does this not prove?

The timings come from one machine type, and ratios vary with the CPU. `Decimal` coordinates are
slower than in python-geohash and pygeohash, two other compiled libraries with their own interfaces.
geocrumb converts one point per call, as geohash2 does. The few differences a caller can notice are
listed in the [compatibility table](COMPAT.md).

Thanks to Leonard Norrgard and Barthelemy Delemotte, the authors of geohash2.

## Links

- Source: <https://github.com/Avarok-Cybersecurity/geocrumb>
- Documentation: <https://geocrumb.avarok.net/docs/>
- More from the same author: <https://avarok.net>, [Citadel Workspace](https://work.avarok.net) (an
  end-to-end encrypted workspace) and [@tbraun96 on X](https://x.com/tbraun96)
