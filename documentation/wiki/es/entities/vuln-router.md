---
title: Enrutador de vulnerabilidades (OSV, NVD, KEV)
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

Decide a qué fuente de datos se envía cada componente, combina las respuestas y
añade el estado de CISA Known Exploited Vulnerabilities (KEV).

## Dónde

- `crates/bomscan-core/src/vuln/mod.rs`: `match_vulnerabilities`,
  `match_offline`, el enrutamiento, la deduplicación y el servidor HTTP de
  pruebas.
- `crates/bomscan-core/src/vuln/kev.rs`: el cliente del catálogo KEV.
- Los clientes de las fuentes: [osv-client](osv-client.md) (`vuln/osv.rs`) y
  [nvd-client](nvd-client.md) (`vuln/nvd.rs`).

## Qué hace

`match_vulnerabilities(components, use_nvd) -> Result<MatchOutcome>`, donde
`MatchOutcome` contiene `vulns`, `gaps` y `unverified`.

### Enrutamiento (`route`)

- Un PURL cuyo tipo está en `OSV_PURL_TYPES` va a OSV: `bitnami`, `cargo`,
  `composer`, `cran`, `gem`, `golang`, `hackage`, `hex`, `maven`, `npm`,
  `nuget`, `pub`, `pypi`, `swift`.
- Un PURL de distribución va a OSV solo para los pares (tipo, espacio de
  nombres) de `OSV_DISTRO_NAMESPACES`: `deb/debian`, `deb/ubuntu`, `rpm/redhat`,
  `rpm/rocky-linux`, `rpm/suse`.
- Sin PURL, o con cualquier otro tipo de PURL (por ejemplo `generic`, `github`,
  `conan`, `apk`), va a NVD.
- Un PURL de Debian o Ubuntu sin un calificador `upstream` utilizable va tanto a
  OSV como a NVD, porque OSV indexa esas distribuciones por paquete fuente.
- `use_nvd` (la opción de la CLI `--nvd`) envía además todos los componentes a
  NVD.

### Servidores inalcanzables

Tras `UNREACHABLE_LIMIT` (3) fallos consecutivos de conexión o de tiempo de
espera, se abandona una fuente: sus componentes restantes pasan a ser lagunas
del análisis sin petición. Así una red que descarta paquetes no bloquea un
trabajo de CI.

### Deduplicación (`deduplicate_vulns`)

Los hallazgos se indexan por (nombre del componente, identificador CVE). Al
combinarlos gana la puntuación CVSS de NVD, gana la versión corregida de OSV,
gana la descripción más larga, se conservan los intervalos estructurados y el
resultado solo es `unconfirmed` si lo eran ambas fuentes. La salida se ordena
por nombre de componente e identificador CVE.

### Enriquecimiento con KEV

`kev::fetch_kev_lookup` descarga el feed JSON de CISA KEV y fija `in_kev` y
`kev_due_date` en los hallazgos que coinciden. Una fecha límite que no puede
analizarse mantiene el CVE en el mapa (`build_lookup`). Si el catálogo no puede
cargarse y hay hallazgos, se registra una laguna para `(all components)` con la
fuente `CISA KEV` (`kev_gap`); sin hallazgos, el análisis sigue completo.

### Componentes no verificados

`unverified_components` enumera los paquetes binarios de Debian o Ubuntu por los
que se preguntó a OSV con un nombre que quizá no indexa, sin hallazgos ni
lagunas. No cambian el código de salida, pero impiden afirmar un resultado
«limpio» (véase [scan-completeness](../concepts/scan-completeness.md)).

### Sin conexión

`match_offline` solo llama a `db::lookup_offline`; véase
[local-database](local-database.md) y
[offline-mode](../concepts/offline-mode.md).

## Cómo ampliarlo

- Añadir un tipo de PURL a `OSV_PURL_TYPES` solo tras comprobarlo contra la API
  real de OSV con un paquete vulnerable conocido. El comentario del código
  explica el coste: un tipo incluido por error produce resultados limpios
  falsos; un tipo que falta solo cuesta una consulta más lenta a NVD.
- `test_http` (`#[cfg(test)]`) sirve respuestas HTTP predefinidas en `127.0.0.1`
  para las pruebas de los clientes de OSV, NVD y KEV; véase
  [testing-strategy](../concepts/testing-strategy.md).

## Relacionado

- [osv-client](osv-client.md)
- [nvd-client](nvd-client.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [data-model](data-model.md)
