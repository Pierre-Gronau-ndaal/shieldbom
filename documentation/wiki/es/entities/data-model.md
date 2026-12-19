---
title: Modelo de datos y errores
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

Los tipos compartidos que fluyen desde el analizador, pasando por la consulta de
vulnerabilidades, hasta los informes, y la regla de los códigos de salida.

## Dónde

- `crates/bomscan-core/src/models.rs`: todos los tipos de datos.
- `crates/bomscan-core/src/errors.rs`: `BomscanError`.

## Qué hace

- `Component`: nombre, versión, proveedor, CPE, PURL, licencias, hashes y el
  `SourceFormat` del que procede. `ParsedSbom` es el formato detectado más la
  lista de componentes.
- `VulnMatch`: un hallazgo para un componente. Además del identificador CVE, la
  gravedad, la puntuación CVSS y la versión corregida, lleva `in_kev` y
  `kev_due_date` (CISA KEV) y `unconfirmed` (NVD no pudo confirmar que esta
  versión esté afectada; véase [nvd-client](nvd-client.md)).
- `Severity::from_cvss`: 9.0 o más es Critical, 7.0 High, 4.0 Medium, más de 0
  Low y, en otro caso, None. `Unknown` se ordena en primer lugar.
- `VulnSource`: `Nvd`, `Osv` o `LocalDb`.
- `AnalysisReport`: el resultado de un análisis. Junto a los hallazgos contiene
  `scan_gaps`, `offline` y `unverified`, los tres campos que deciden si un
  resultado limpio es fiable (véase
  [scan-completeness](../concepts/scan-completeness.md)).
- `ScanGap`: una consulta que no dio una respuesta fiable (componente, versión,
  fuente, motivo). `ScanGap::ALL_COMPONENTS` es `(all components)`.

### Códigos de salida

`AnalysisReport::exit_code(threshold)`:

| Código | Significado                                                               |
| ------ | ------------------------------------------------------------------------- |
| 2      | Al menos una laguna del análisis. Tiene prioridad sobre todo lo demás.    |
| 1      | Un hallazgo igual o superior al umbral, o cualquier problema de licencia. |
| 0      | Ninguno de los anteriores.                                                |

La CLI también sale con 2 ante un error de análisis sintáctico, un SBOM sin
componentes y una base de datos sin conexión caducada (véase [cli](cli.md)).

### Errores

`BomscanError` tiene ocho variantes (`UnsupportedFormat`, `ParseError`,
`DatabaseError`, `NetworkError`, `FileNotFound`, `InputTooLarge`,
`TooManyComponents`, `MaliciousXml`). Su texto `Display` forma parte de la
salida de la CLI; la prueba unitaria `display_text_is_stable` lo fija.

## Cómo ampliarlo

- Un campo nuevo en `AnalysisReport` o `VulnMatch` que el JSON antiguo no tiene
  necesita `#[serde(default)]`, como lo tienen `scan_gaps`, `offline`,
  `unverified` y `unconfirmed`.
- Un cambio en la regla de los códigos de salida cambia el contrato de CI
  descrito en la [Guía del usuario](../../../User_Guide.es.md); hay que
  actualizar ambos.

## Relacionado

- [scan-completeness](../concepts/scan-completeness.md)
- [report](report.md)
- [parser](parser.md)
