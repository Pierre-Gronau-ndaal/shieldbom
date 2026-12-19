---
title: Data model and errors
type: entity
paths:
  - crates/bomscan-core/src/models.rs
  - crates/bomscan-core/src/errors.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [models, exit-codes, errors]
---

The shared types that flow from the parser through the vulnerability lookup to
the reports, and the exit code rule.

## Where

- `crates/bomscan-core/src/models.rs`: all data types.
- `crates/bomscan-core/src/errors.rs`: `BomscanError`.

## What it does

- `Component`: name, version, supplier, CPE, PURL, licenses, hashes and the
  `SourceFormat` it came from. `ParsedSbom` is the detected format plus the
  component list.
- `VulnMatch`: one finding for one component. Besides the CVE ID, severity, CVSS
  score and fixed version it carries `in_kev` and `kev_due_date` (CISA KEV) and
  `unconfirmed` (NVD could not confirm that this version is affected; see
  [nvd-client](nvd-client.md)).
- `Severity::from_cvss`: 9.0 and above is Critical, 7.0 High, 4.0 Medium, above
  0 Low, otherwise None. `Unknown` sorts highest.
- `VulnSource`: `Nvd`, `Osv` or `LocalDb`.
- `AnalysisReport`: the result of one scan. Next to the findings it holds
  `scan_gaps`, `offline` and `unverified`, the three fields that decide whether
  a clean result can be trusted (see
  [scan-completeness](../concepts/scan-completeness.md)).
- `ScanGap`: a lookup that did not produce a trustworthy answer (component,
  version, source, reason). `ScanGap::ALL_COMPONENTS` is `(all components)`.

### Exit codes

`AnalysisReport::exit_code(threshold)`:

| Code | Meaning                                                       |
| ---- | ------------------------------------------------------------- |
| 2    | At least one scan gap. Takes precedence over everything else. |
| 1    | A finding at or above the threshold, or any license issue.    |
| 0    | Neither of the above.                                         |

The CLI also exits 2 for a parse error, an SBOM with no components and a stale
offline database (see [cli](cli.md)).

### Errors

`BomscanError` has eight variants (`UnsupportedFormat`, `ParseError`,
`DatabaseError`, `NetworkError`, `FileNotFound`, `InputTooLarge`,
`TooManyComponents`, `MaliciousXml`). Their `Display` text is part of the CLI
output; the unit test `display_text_is_stable` pins it.

## How to extend

- A new field on `AnalysisReport` or `VulnMatch` that older JSON does not have
  needs `#[serde(default)]`, as `scan_gaps`, `offline`, `unverified` and
  `unconfirmed` have.
- A change to the exit code rule changes the CI contract described in the
  [User Guide](../../../User_Guide.md); update both.

## Related

- [scan-completeness](../concepts/scan-completeness.md)
- [report](report.md)
- [parser](parser.md)
