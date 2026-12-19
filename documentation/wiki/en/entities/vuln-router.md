---
title: Vulnerability router (OSV, NVD, KEV)
type: entity
paths:
  - crates/bomscan-core/src/vuln/mod.rs
  - crates/bomscan-core/src/vuln/kev.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, routing, dedup, kev]
---

Decides which data source each component is sent to, merges the answers and adds
the CISA Known Exploited Vulnerabilities (KEV) status.

## Where

- `crates/bomscan-core/src/vuln/mod.rs`: `match_vulnerabilities`,
  `match_offline`, routing, deduplication and the test HTTP server.
- `crates/bomscan-core/src/vuln/kev.rs`: the KEV catalogue client.
- The source clients: [osv-client](osv-client.md) (`vuln/osv.rs`) and
  [nvd-client](nvd-client.md) (`vuln/nvd.rs`).

## What it does

`match_vulnerabilities(components, use_nvd) -> Result<MatchOutcome>`, where
`MatchOutcome` holds `vulns`, `gaps` and `unverified`.

### Routing (`route`)

- A PURL whose type is in `OSV_PURL_TYPES` goes to OSV: `bitnami`, `cargo`,
  `composer`, `cran`, `gem`, `golang`, `hackage`, `hex`, `maven`, `npm`,
  `nuget`, `pub`, `pypi`, `swift`.
- A distribution PURL goes to OSV only for the (type, namespace) pairs in
  `OSV_DISTRO_NAMESPACES`: `deb/debian`, `deb/ubuntu`, `rpm/redhat`,
  `rpm/rocky-linux`, `rpm/suse`.
- No PURL, or any other PURL type (for example `generic`, `github`, `conan`,
  `apk`), goes to NVD.
- A Debian or Ubuntu PURL without a usable `upstream` qualifier goes to both OSV
  and NVD, because OSV indexes those distributions by source package.
- `use_nvd` (the CLI flag `--nvd`) sends every component to NVD as well.

### Unreachable hosts

After `UNREACHABLE_LIMIT` (3) consecutive connect or timeout failures, a source
is given up: its remaining components become scan gaps without a request. This
stops a network that drops packets from stalling a CI job.

### Deduplication (`deduplicate_vulns`)

Findings are keyed by (component name, CVE ID). On a merge the NVD CVSS score
wins, the OSV fixed version wins, the longer description wins, structured ranges
are kept, and the result is `unconfirmed` only if both sources were. The output
is sorted by component name and CVE ID.

### KEV enrichment

`kev::fetch_kev_lookup` downloads the CISA KEV JSON feed and sets `in_kev` and
`kev_due_date` on matching findings. A due date that cannot be parsed keeps the
CVE in the map (`build_lookup`). If the catalogue cannot be loaded and there are
findings, one gap for `(all components)` with source `CISA KEV` is recorded
(`kev_gap`); with no findings the scan stays complete.

### Unverified components

`unverified_components` lists Debian or Ubuntu binary packages that OSV was
asked about under a name it may not index, that had no findings and no gap. They
do not change the exit code but block a "clean" claim (see
[scan-completeness](../concepts/scan-completeness.md)).

### Offline

`match_offline` calls `db::lookup_offline` only; see
[local-database](local-database.md) and
[offline-mode](../concepts/offline-mode.md).

## How to extend

- Add a PURL type to `OSV_PURL_TYPES` only after a check against the live OSV
  API with a known-vulnerable package. The code comment explains the cost: a
  type that is wrongly listed produces false clean results; a missing type only
  costs a slower NVD lookup.
- `test_http` (`#[cfg(test)]`) serves canned HTTP responses on `127.0.0.1` for
  the OSV, NVD and KEV client tests; see
  [testing-strategy](../concepts/testing-strategy.md).

## Related

- [osv-client](osv-client.md)
- [nvd-client](nvd-client.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [data-model](data-model.md)
