---
title: Output dei rapporti e badge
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

Genera un `AnalysisReport` in uno di cinque formati e scrive il badge SVG
facoltativo.

## Dove

- `crates/bomscan-core/src/report/mod.rs`: `OutputFormat`, `ProductMetadata`,
  `render`, `render_with_product`, `write_report`, l'output in tabella e JSON e
  le funzioni di supporto per il testo.
- `report/sarif.rs`: SARIF 2.1.0 (`to_sarif_string`).
- `report/html.rs` con `template.html`: il rapporto HTML (Tera).
- `report/cra.rs` con `cra_template.html`: il rapporto EU CRA (Tera).
- `report/badge.rs`: il badge SVG nello stile di shields.io.

## Che cosa fa

- `OutputFormat`: `Table` (predefinito), `Json`, `Sarif`, `Html`, `Cra`. Con la
  feature `cli` deriva `clap::ValueEnum`.
- `render_with_product` passa stdout e stderr a
  `write_report(out, err, report, format, product)`. I test passano dei buffer.
- Il rapporto va in `out`. Il testo `DISCLAIMER` va in `err` per ogni formato
  tranne la tabella, che lo stampa da sé. Così JSON e SARIF su stdout restano
  analizzabili.
- `can_claim_no_issues` permette "No issues found." solo per un'analisi
  completa, online, interamente verificata, senza risultati e senza problemi di
  licenza.
- Sicurezza del terminale: `strip_ansi` rimuove le sequenze di escape dalle
  stringhe dello SBOM; `single_line` sostituisce i caratteri di controllo;
  `format_scan_gap` costruisce una descrizione della lacuna su una sola riga.
- Vengono elencate al massimo `MAX_LISTED_GAPS` (50) lacune; le altre vengono
  contate. SARIF riporta le lacune come notifiche `error` e i componenti non
  verificati come una notifica `warning` (`gap_notifications`).
- `ProductMetadata` porta l'identificazione del prodotto per il CRA dalla CLI
  (`--product-name`, `--product-version`, `--manufacturer`, `--support-period`,
  `--update-mechanism`). `missing_identification` indica i primi tre quando sono
  vuoti; il rapporto contiene allora dei segnaposto espliciti.

### Badge

`write_badge(report, path)` scrive tramite [capfs](capfs.md) (`open_parent`,
`WriteMode::Replace`). `generate_badge_svg` sceglie, in ordine: grigio "scan
incomplete", rosso "N critical", arancione "N high", giallo "N vulns", grigio
"offline scan", grigio "0 vulns (unverified)", verde "0 vulns".

## Come estenderlo

- Un nuovo formato: aggiungere una variante di `OutputFormat` e un ramo del
  match in `write_report`. Decidere dove va l'avvertenza.
- Ogni nuovo punto che mostra il risultato deve rispettare
  [scan-completeness](../concepts/scan-completeness.md): nessun output pulito o
  verde per un'analisi incompleta, offline o non verificata.
- La suite Playwright in `test/playwright/` genera i rapporti HTML e CRA in un
  browser.

## Correlati

- [data-model](data-model.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [REFERENCE.md](../../../../REFERENCE.md)
