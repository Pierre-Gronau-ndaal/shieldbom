---
title: Completitud del análisis y lagunas de análisis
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

## Qué es

Un escáner de vulnerabilidades que dice "0 vulnerabilidades" tras una consulta
fallida da una falsa sensación de seguridad. bomscan trata toda consulta que no
dio una respuesta completa y analizada como una laguna registrada, y nunca
presenta como limpio un resultado con una laguna.

## Cómo lo usa este proyecto

Tres señales en `AnalysisReport` (`crates/bomscan-core/src/models.rs`):

| Señal        | Se establece cuando                                                                | Efecto en el código de salida |
| ------------ | ---------------------------------------------------------------------------------- | ----------------------------- |
| `scan_gaps`  | Una consulta falló, se truncó o no fue posible.                                    | Código de salida 2            |
| `unverified` | Un paquete binario de Debian/Ubuntu no tuvo hallazgos ni nombre de paquete fuente. | Ninguno                       |
| `offline`    | El análisis usó solo la base de datos local.                                       | Ninguno                       |

Cada una de las tres impide declarar un resultado limpio: la tabla no imprime
"No issues found." (`can_claim_no_issues` en `report/mod.rs`) y la insignia no
es verde (`generate_badge_svg` en `report/badge.rs`).

Aparte de estas, un hallazgo individual puede ser `unconfirmed`: la NVD no pudo
confirmar que esta versión esté afectada. Permanece en el informe y se cuenta en
`AnalysisStats::unconfirmed`.

### De dónde proceden las lagunas

- OSV ([osv-client](../entities/osv-client.md)): sin PURL, sin versión, error
  HTTP, respuesta ilegible, más de 10 páginas de resultados, servidor
  inalcanzable.
- NVD ([nvd-client](../entities/nvd-client.md)): sin versión, error HTTP tras
  los reintentos, más de 5 páginas de resultados, una respuesta sin
  `totalResults`, servidor inalcanzable.
- Tras 3 fallos consecutivos por servidor inalcanzable se abandona una fuente, y
  el resto de sus componentes pasan a ser lagunas sin petición
  ([vuln-router](../entities/vuln-router.md)).
- CISA KEV: una única laguna `(all components)`, solo cuando falló el catálogo y
  hay hallazgos.

Los hallazgos leídos antes de un fallo se conservan junto a la laguna, de modo
que una respuesta parcial no puede ocultar un CVE conocido.

### Cómo lo muestran las salidas

- CLI: "Warning: SCAN INCOMPLETE" en stderr con hasta 10 lagunas
  (`warn_scan_gaps` en `crates/bomscan-cli/src/main.rs`), código de salida 2.
- SARIF: una notificación `error` por laguna, hasta 50, más un recuento; una
  `warning` para los componentes sin verificar.
- Insignia: "scan incomplete", "offline scan" o "0 vulns (unverified)" en gris.

`db update` sigue la misma regla: una actualización incompleta termina con el
código 2 y deja `last_updated` sin cambios
([local-database](../entities/local-database.md)).

## Relacionado

- [data-model](../entities/data-model.md)
- [offline-mode](offline-mode.md)
- [report](../entities/report.md)
- [Guía de resolución de problemas](../../../Troubleshooting_Guide.es.md)
