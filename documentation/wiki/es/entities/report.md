---
title: Salida de informes e insignia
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

Genera un `AnalysisReport` en uno de cinco formatos y escribe la insignia SVG
opcional.

## Dónde

- `crates/bomscan-core/src/report/mod.rs`: `OutputFormat`, `ProductMetadata`,
  `render`, `render_with_product`, `write_report`, la salida en tabla y JSON, y
  funciones auxiliares de texto.
- `report/sarif.rs`: SARIF 2.1.0 (`to_sarif_string`).
- `report/html.rs` con `template.html`: el informe HTML (Tera).
- `report/cra.rs` con `cra_template.html`: el informe CRA de la UE (Tera).
- `report/badge.rs`: la insignia SVG al estilo de shields.io.

## Qué hace

- `OutputFormat`: `Table` (por defecto), `Json`, `Sarif`, `Html`, `Cra`. Con la
  característica `cli` deriva `clap::ValueEnum`.
- `render_with_product` pasa stdout y stderr a
  `write_report(out, err, report, format, product)`. Las pruebas pasan búferes.
- El informe va a `out`. El texto `DISCLAIMER` va a `err` en todos los formatos
  salvo la tabla, que lo muestra ella misma. Así JSON y SARIF en stdout siguen
  siendo analizables.
- `can_claim_no_issues` permite "No issues found." solo para un análisis
  completo, en línea y totalmente verificado, sin hallazgos ni problemas de
  licencia.
- Seguridad del terminal: `strip_ansi` elimina las secuencias de escape de las
  cadenas del SBOM; `single_line` sustituye los caracteres de control;
  `format_scan_gap` construye una descripción de laguna en una sola línea.
- Se listan hasta `MAX_LISTED_GAPS` (50) lagunas; el resto se cuenta. SARIF
  notifica las lagunas como notificaciones `error` y los componentes no
  verificados como una notificación `warning` (`gap_notifications`).
- `ProductMetadata` lleva la identificación del producto para el CRA desde la
  CLI (`--product-name`, `--product-version`, `--manufacturer`,
  `--support-period`, `--update-mechanism`). `missing_identification` nombra los
  tres primeros cuando están vacíos; el informe contiene entonces marcadores de
  posición explícitos.

### Insignia

`write_badge(report, path)` escribe mediante [capfs](capfs.md) (`open_parent`,
`WriteMode::Replace`). `generate_badge_svg` elige, por este orden: gris "scan
incomplete", rojo "N critical", naranja "N high", amarillo "N vulns", gris
"offline scan", gris "0 vulns (unverified)", verde "0 vulns".

## Cómo ampliarlo

- Un formato nuevo: añadir una variante de `OutputFormat` y una rama del `match`
  en `write_report`. Decidir adónde va el aviso legal.
- Todo lugar nuevo que muestre el resultado debe respetar
  [scan-completeness](../concepts/scan-completeness.md): ninguna salida limpia
  ni verde para un análisis incompleto, sin conexión o no verificado.
- La batería de Playwright de `test/playwright/` muestra los informes HTML y CRA
  en un navegador.

## Relacionado

- [data-model](data-model.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [REFERENCE.md](../../../../REFERENCE.md)
