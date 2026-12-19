---
title: Berichtsausgabe und Badge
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

Gibt einen `AnalysisReport` in einem von fünf Formaten aus und schreibt das
optionale SVG-Badge.

## Wo

- `crates/bomscan-core/src/report/mod.rs`: `OutputFormat`, `ProductMetadata`,
  `render`, `render_with_product`, `write_report`, die Ausgabe als Tabelle und
  JSON sowie Texthilfen.
- `report/sarif.rs`: SARIF 2.1.0 (`to_sarif_string`).
- `report/html.rs` mit `template.html`: der HTML-Bericht (Tera).
- `report/cra.rs` mit `cra_template.html`: der EU-CRA-Bericht (Tera).
- `report/badge.rs`: das SVG-Badge im Stil von shields.io.

## Was es tut

- `OutputFormat`: `Table` (Standard), `Json`, `Sarif`, `Html`, `Cra`. Mit dem
  Feature `cli` leitet es `clap::ValueEnum` ab.
- `render_with_product` übergibt stdout und stderr an
  `write_report(out, err, report, format, product)`. Tests übergeben Puffer.
- Der Bericht geht an `out`. Der Text `DISCLAIMER` geht bei jedem Format an
  `err`, außer bei der Tabelle, die ihn selbst ausgibt. So bleiben JSON und
  SARIF auf stdout parsebar.
- `can_claim_no_issues` erlaubt "No issues found." nur für einen vollständigen,
  online durchgeführten, vollständig geprüften Scan ohne Befunde und ohne
  Lizenzprobleme.
- Sicherheit im Terminal: `strip_ansi` entfernt Escape-Sequenzen aus
  SBOM-Strings; `single_line` ersetzt Steuerzeichen; `format_scan_gap` baut eine
  einzeilige Beschreibung der Lücke.
- Bis zu `MAX_LISTED_GAPS` (50) Lücken werden aufgelistet; der Rest wird
  gezählt. SARIF meldet Lücken als `error`-Notifications und ungeprüfte
  Komponenten als eine `warning`-Notification (`gap_notifications`).
- `ProductMetadata` trägt die CRA-Produktidentifikation aus der CLI
  (`--product-name`, `--product-version`, `--manufacturer`, `--support-period`,
  `--update-mechanism`). `missing_identification` nennt die ersten drei, wenn
  sie leer sind; der Bericht enthält dann ausdrückliche Platzhalter.

### Badge

`write_badge(report, path)` schreibt über [capfs](capfs.md) (`open_parent`,
`WriteMode::Replace`). `generate_badge_svg` wählt in dieser Reihenfolge: grau
"scan incomplete", rot "N critical", orange "N high", gelb "N vulns", grau
"offline scan", grau "0 vulns (unverified)", grün "0 vulns".

## Wie erweitern

- Ein neues Format: eine Variante von `OutputFormat` und einen Match-Zweig in
  `write_report` ergänzen. Festlegen, wohin der Haftungsausschluss geht.
- Jede neue Stelle, die das Ergebnis zeigt, muss
  [scan-completeness](../concepts/scan-completeness.md) beachten: keine saubere
  oder grüne Ausgabe für einen unvollständigen, Offline- oder ungeprüften Scan.
- Die Playwright-Suite in `test/playwright/` stellt die HTML- und CRA-Berichte
  in einem Browser dar.

## Verwandte Seiten

- [data-model](data-model.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [REFERENCE.md](../../../../REFERENCE.md)
