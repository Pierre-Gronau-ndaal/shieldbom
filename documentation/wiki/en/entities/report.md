---
title: Report output and badge
type: entity
paths:
  - crates/bomscan-core/src/report/mod.rs
  - crates/bomscan-core/src/report/sarif.rs
  - crates/bomscan-core/src/report/html.rs
  - crates/bomscan-core/src/report/cra.rs
  - crates/bomscan-core/src/report/badge.rs
  - crates/bomscan-core/src/report/template.html
  - crates/bomscan-core/src/report/cra_template.html
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [report, sarif, html, cra, badge]
---

Renders an `AnalysisReport` in one of five formats and writes the optional SVG
badge.

## Where

- `crates/bomscan-core/src/report/mod.rs`: `OutputFormat`, `ProductMetadata`,
  `render`, `render_with_product`, `write_report`, the table and JSON output,
  and text helpers.
- `report/sarif.rs`: SARIF 2.1.0 (`to_sarif_string`).
- `report/html.rs` with `template.html`: the HTML report (Tera).
- `report/cra.rs` with `cra_template.html`: the EU CRA report (Tera).
- `report/badge.rs`: the shields.io-style SVG badge.

## What it does

- `OutputFormat`: `Table` (default), `Json`, `Sarif`, `Html`, `Cra`. With the
  `cli` feature it derives `clap::ValueEnum`.
- `render_with_product` passes stdout and stderr to
  `write_report(out, err, report, format, product)`. Tests pass buffers.
- The report goes to `out`. The `DISCLAIMER` text goes to `err` for every format
  except the table, which prints it itself. This keeps JSON and SARIF on stdout
  parseable.
- `can_claim_no_issues` allows "No issues found." only for a complete, online,
  fully verified scan with no findings and no license issues.
- Terminal safety: `strip_ansi` removes escape sequences from SBOM strings;
  `single_line` replaces control characters; `format_scan_gap` builds a one-line
  gap description.
- Up to `MAX_LISTED_GAPS` (50) gaps are listed; the rest are counted. SARIF
  reports gaps as `error` notifications and unverified components as one
  `warning` notification (`gap_notifications`).
- `ProductMetadata` carries the CRA product identification from the CLI
  (`--product-name`, `--product-version`, `--manufacturer`, `--support-period`,
  `--update-mechanism`). `missing_identification` names the first three when
  they are empty; the report then contains explicit placeholders.

### Badge

`write_badge(report, path)` writes through [capfs](capfs.md) (`open_parent`,
`WriteMode::Replace`). `generate_badge_svg` picks, in order: grey "scan
incomplete", red "N critical", orange "N high", yellow "N vulns", grey "offline
scan", grey "0 vulns (unverified)", green "0 vulns".

## How to extend

- A new format: add an `OutputFormat` variant and a match arm in `write_report`.
  Decide where the disclaimer goes.
- Any new place that shows the result must respect
  [scan-completeness](../concepts/scan-completeness.md): no clean or green
  output for an incomplete, offline or unverified scan.
- The Playwright suite in `test/playwright/` renders the HTML and CRA reports in
  a browser.

## Related

- [data-model](data-model.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [REFERENCE.md](../../../../REFERENCE.md)
