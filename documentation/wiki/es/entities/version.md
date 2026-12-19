---
title: Comparador de versiones
type: entity
paths:
  - crates/bomscan-core/src/version.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [version, semver, cpe, kani]
---

Analiza y ordena las cadenas de versión que aparecen en los SBOM y en los
avisos, y compara los nombres de proveedor y producto de los CPE.

## Dónde

`crates/bomscan-core/src/version.rs`.

## Qué hace

- `SemVer::parse(input) -> Option<SemVer>` acepta `1.2.3`, versiones previas
  (`1.2.3-alpha.1`, `1.2.3-rc1`), formas abreviadas (`1.2` es `1.2.0`, `1` es
  `1.0.0`), versiones con letra de OpenSSL
  (`1.0.1 < 1.0.1a < 1.0.1z < 1.0.1za < 1.0.2`) y un cuarto segmento (`1.2.3.4`,
  habitual en firmware; `1.2.3` es igual a `1.2.3.0`).
- La igualdad sigue al orden: `a == b` exactamente cuando `a.cmp(b)` es `Equal`.
- `VersionRange::from_nvd` construye un intervalo a partir de los cuatro límites
  de NVD. Un límite presente pero no analizable fija `unparsed`, para que el
  intervalo no se amplíe al descartarlo. El comentario del código recoge el
  motivo: v0.3.2 notificó Heartbleed en OpenSSL 3.0.8.
- `fuzzy_vendor_match` compara los nombres de proveedor del CPE y del componente
  tras quitar `NVD_NAME_SUFFIXES` (`_project`, `_software_foundation`,
  `_developers`, `_team`, `_org`). Un nombre vacío nunca coincide.
- `parse_cpe_parts` divide una cadena CPE en `CpeParts`.

## Llamantes principales

- [nvd-client](nvd-client.md): comprobaciones de CPE y de intervalos.
- [local-database](local-database.md): `range_contains` e `is_version_affected`
  en la consulta sin conexión.

## Cómo ampliarlo

- Las pruebas de Kani están en el módulo `proofs` bajo `#[cfg(kani)]` al final
  del archivo; se ejecutan con `cargo kani -p bomscan-core`.
- Pruebas de propiedades: `crates/bomscan-core/tests/proptest_version.rs` (orden
  total, análisis que nunca provoca pánico, intervalos coherentes con el orden,
  coincidencia de proveedores simétrica).
- Miri ejecuta las pruebas unitarias de `version::` en el flujo de trabajo Deep
  testing.
- Una grafía de versión nueva necesita una prueba unitaria, un caso de proptest
  si cambia el orden y la comprobación de que los arneses de Kani siguen
  cumpliéndose.

## Relacionado

- [nvd-client](nvd-client.md)
- [testing-strategy](../concepts/testing-strategy.md)
