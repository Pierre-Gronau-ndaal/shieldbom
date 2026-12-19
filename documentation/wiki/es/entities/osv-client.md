---
title: Cliente de OSV.dev
type: entity
paths:
  - crates/bomscan-core/src/vuln/osv.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, osv, purl]
---

Consulta la API de OSV.dev (`https://api.osv.dev/v1/query`) para cada componente
que el [vuln-router](vuln-router.md) envía a OSV.

## Dónde

`crates/bomscan-core/src/vuln/osv.rs`. El módulo es `pub(crate)` porque la base
de datos local y el enrutador reutilizan algunas de sus funciones auxiliares.

## Qué hace

- `query_batch(components)` devuelve hallazgos y lagunas del análisis. Llama a
  `query_batch_at(url, ...)`, que las pruebas dirigen a un servidor local.
- Tiempos de espera: 10 segundos para conectar, 30 segundos por petición. El
  cliente procede de [http-tls](http-tls.md).
- `build_query` prepara la petición:
  - elimina el calificador `distro`, porque OSV lo interpreta como nombre de
    versión de la distribución y responde «nada» para las grafías que no conoce;
  - reescribe un paquete binario de Debian o Ubuntu a su paquete fuente con el
    calificador `upstream` (`to_source_package`); nombres o versiones no válidos
    en `upstream` dejan el PURL sin cambios;
  - envía un `version` aparte solo cuando el PURL no lo tiene, porque OSV
    rechaza con HTTP 400 una versión en ambos lugares.
- Cada componente se lee hasta su última página de resultados, con un máximo de
  `MAX_PAGES` (10). Más páginas se registran como laguna ("results truncated").
- Los hallazgos leídos antes de un fallo se conservan, junto con la laguna.
- Lagunas sin petición: sin PURL, sin versión u OSV inalcanzable (véase la racha
  de inalcanzabilidad en [vuln-router](vuln-router.md)).
- `cvss_v3_base_score` calcula una puntuación base CVSS v3 a partir de una
  cadena de vector, para los avisos que solo publican el vector.

## Cómo ampliarlo

- Cambiar la forma de la petición en `build_query` y comprobar el efecto con las
  pruebas unitarias del mismo archivo y con
  `crates/bomscan-cli/tests/known_answer_live.rs` (en vivo, ignorada por
  defecto).
- Mantener la regla de que un fallo se convierte en un `ScanGap`; no devolver
  nunca una lista vacía para una consulta fallida.

## Relacionado

- [vuln-router](vuln-router.md)
- [local-database](local-database.md) (usa la misma API para `db update`)
- [scan-completeness](../concepts/scan-completeness.md)
