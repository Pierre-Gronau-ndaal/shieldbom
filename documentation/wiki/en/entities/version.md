---
title: Version comparator
type: entity
paths:
  - crates/bomscan-core/src/version.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [version, semver, cpe, kani]
---

Parses and orders the version strings found in SBOMs and advisories, and matches
CPE vendor and product names.

## Where

`crates/bomscan-core/src/version.rs`.

## What it does

- `SemVer::parse(input) -> Option<SemVer>` accepts `1.2.3`, pre-releases
  (`1.2.3-alpha.1`, `1.2.3-rc1`), short forms (`1.2` is `1.2.0`, `1` is
  `1.0.0`), OpenSSL letter releases
  (`1.0.1 < 1.0.1a < 1.0.1z < 1.0.1za < 1.0.2`) and a fourth segment (`1.2.3.4`,
  common in firmware; `1.2.3` equals `1.2.3.0`).
- Equality follows the order: `a == b` exactly when `a.cmp(b)` is `Equal`.
- `VersionRange::from_nvd` builds a range from the four NVD boundaries. A
  boundary that is present but cannot be parsed sets `unparsed`, so the range is
  not widened by dropping it. The code comment records why: v0.3.2 reported
  Heartbleed on OpenSSL 3.0.8.
- `fuzzy_vendor_match` compares CPE vendor and component names after removing
  `NVD_NAME_SUFFIXES` (`_project`, `_software_foundation`, `_developers`,
  `_team`, `_org`). An empty name never matches.
- `parse_cpe_parts` splits a CPE string into `CpeParts`.

## Key callers

- [nvd-client](nvd-client.md): CPE and range checks.
- [local-database](local-database.md): `range_contains` and
  `is_version_affected` in the offline lookup.

## How to extend

- Kani proofs live in the `proofs` module under `#[cfg(kani)]` at the end of the
  file; run them with `cargo kani -p bomscan-core`.
- Property tests: `crates/bomscan-core/tests/proptest_version.rs` (total order,
  parse that never panics, ranges that agree with the order, symmetric vendor
  matching).
- Miri runs the `version::` unit tests in the Deep testing workflow.
- A new version spelling needs a unit test, a proptest case if it changes the
  order, and a check that the Kani harnesses still hold.

## Related

- [nvd-client](nvd-client.md)
- [testing-strategy](../concepts/testing-strategy.md)
