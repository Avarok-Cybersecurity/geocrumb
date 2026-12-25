# Changelog

All notable changes to geocrumb are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-25

### Added

- The geohash2 1.1 interface: `encode`, `decode` and `decode_exactly`, with the same results and
  exceptions, and the `geocrumb.geohash` submodule.
- A Rust core: cell index and bit interleaving for up to 12 characters, binary64 bisection beyond,
  exact decimal text.
- Proof: 30,301 recorded behaviours, differential tests against geohash2, property tests and a
  fuzz target.
- Benchmarks against geohash2 1.1, python-geohash 0.9.2 and pygeohash 3.6.0 on GitHub-hosted
  runners.

[Unreleased]: https://github.com/Avarok-Cybersecurity/geocrumb/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Avarok-Cybersecurity/geocrumb/releases/tag/v0.1.0
