# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| default branch (`main`) | yes |
| latest 0.x minor | yes |
| anything else | no |

Security fixes ship in a patch release of the latest minor version.

## Reporting a vulnerability

Please report privately, not in a public issue: open a private security advisory at
<https://github.com/Avarok-Cybersecurity/geocrumb/security/advisories/new>.

Include the geocrumb version or commit, the Rust version, and a minimal program that shows
the problem. Expect an acknowledgement within a few days. Fixes are developed privately and
disclosed with the patched release, crediting the reporter unless you prefer otherwise.

## Threat model

geocrumb converts coordinates to geohash strings and parses geohash strings supplied by the
caller back into coordinates. Its Rust core performs no I/O and forbids `unsafe` code; the
Python extension is a thin PyO3 layer.

**In scope:**

- memory unsafety of any kind, including in a dependency we rely on;
- a crash, abort or Python exception other than those geohash2 1.1 raises for the same
  input (docs/spec/);
- unbounded memory growth, a hang, or super-linear time in the length of the input string or
  the requested precision.

**Out of scope:**

- Exceptions raised by, or side effects of, the caller's own objects (for example a float
  subclass whose `__float__` raises).
- Behaviour that matches geohash2 1.1 and is documented in `docs/COMPAT.md`.
