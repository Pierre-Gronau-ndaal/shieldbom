---
title: Scan completeness and scan gaps
type: concept
paths:
  - crates/bomscan-core/src/models.rs
  - crates/bomscan-core/src/vuln/mod.rs
  - crates/bomscan-core/src/vuln/osv.rs
  - crates/bomscan-core/src/vuln/nvd.rs
  - crates/bomscan-core/src/report/mod.rs
  - crates/bomscan-core/src/report/badge.rs
  - crates/bomscan-core/src/report/sarif.rs
  - crates/bomscan-cli/src/main.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [completeness, scan-gap, exit-codes]
---

## What it is

A vulnerability scanner that says "0 vulnerabilities" after a failed lookup
gives false assurance. bomscan treats every lookup that did not give a complete,
parsed answer as a recorded gap, and never presents a result with a gap as
clean.

## How this project uses it

Three signals on `AnalysisReport` (`crates/bomscan-core/src/models.rs`):

| Signal       | Set when                                                                   | Exit code effect |
| ------------ | -------------------------------------------------------------------------- | ---------------- |
| `scan_gaps`  | A lookup failed, was truncated or was not possible.                        | Exit code 2      |
| `unverified` | A Debian/Ubuntu binary package had no findings and no source package name. | None             |
| `offline`    | The scan used only the local database.                                     | None             |

Each of the three stops a clean claim: the table does not print "No issues
found." (`can_claim_no_issues` in `report/mod.rs`) and the badge is not green
(`generate_badge_svg` in `report/badge.rs`).

Separate from these, a single finding can be `unconfirmed`: NVD could not
confirm that this version is affected. It stays in the report and is counted in
`AnalysisStats::unconfirmed`.

### Where gaps come from

- OSV ([osv-client](../entities/osv-client.md)): no PURL, no version, HTTP
  error, unreadable response, more than 10 result pages, host unreachable.
- NVD ([nvd-client](../entities/nvd-client.md)): no version, HTTP error after
  retries, more than 5 result pages, a response without `totalResults`, host
  unreachable.
- After 3 consecutive unreachable failures a source is given up and the rest of
  its components become gaps without a request
  ([vuln-router](../entities/vuln-router.md)).
- CISA KEV: one `(all components)` gap, only when the catalogue failed and there
  are findings.

Findings read before a failure are kept next to the gap, so a partial answer
cannot hide a known CVE.

### How the outputs show it

- CLI: "Warning: SCAN INCOMPLETE" on stderr with up to 10 gaps (`warn_scan_gaps`
  in `crates/bomscan-cli/src/main.rs`), exit code 2.
- SARIF: one `error` notification per gap, up to 50, plus a count; one `warning`
  for unverified components.
- Badge: grey "scan incomplete", "offline scan" or "0 vulns (unverified)".

`db update` follows the same rule: an incomplete update exits with code 2 and
leaves `last_updated` unchanged
([local-database](../entities/local-database.md)).

## Related

- [data-model](../entities/data-model.md)
- [offline-mode](offline-mode.md)
- [report](../entities/report.md)
- [Troubleshooting Guide](../../../Troubleshooting_Guide.md)
