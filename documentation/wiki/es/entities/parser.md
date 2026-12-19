---
title: Analizador de SBOM y comprobación de licencias
type: entity
paths:
  - crates/bomscan-core/src/parser/mod.rs
  - crates/bomscan-core/src/parser/spdx.rs
  - crates/bomscan-core/src/parser/cyclonedx.rs
  - crates/bomscan-core/src/license/mod.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [parser, spdx, cyclonedx, license, fuzzing]
---

Lee un archivo SBOM y lo convierte en la lista de componentes, independiente del
formato, que usan todos los pasos posteriores.

## Dónde

- `crates/bomscan-core/src/parser/mod.rs`: el punto de entrada `parse_sbom`, la
  detección del formato, el saneador de nombres y los cuerpos de fuzzing
  compartidos.
- `crates/bomscan-core/src/parser/spdx.rs`: SPDX 2.3 JSON (`parse_json`) y
  Tag-Value (`parse_tag_value`).
- `crates/bomscan-core/src/parser/cyclonedx.rs`: CycloneDX JSON (`parse_json`) y
  XML (`parse_xml`), versiones 1.4 a 1.7.
- `crates/bomscan-core/src/license/mod.rs`: la comprobación de licencias que se
  ejecuta sobre los componentes analizados.

## Qué hace

- `parse_sbom(path) -> Result<ParsedSbom>` abre el archivo una vez y toma el
  tamaño del descriptor abierto, de modo que la comprobación de tamaño y la
  lectura ven el mismo archivo. Los archivos de más de 50 MB (`MAX_FILE_SIZE`)
  se rechazan con `BomscanError::InputTooLarge`; `read_capped` rechaza también
  un archivo que creció después de la comprobación.
- `detect_format` mira primero el nombre del archivo (`.spdx.json`, `.spdx`,
  `.spdx.tv`, `.cdx.json`, `.bom.json`, `.cdx.xml`, `.bom.xml`) y después el
  contenido (`spdxVersion`, `bomFormat`, `SPDXVersion:` o XML que contiene
  `cyclonedx`). Para CycloneDX la detección solo elige entre JSON y XML; el
  analizador lee la versión de la especificación y fija el `SourceFormat` que
  muestran los informes.
- Más de 100 000 componentes (`MAX_COMPONENT_COUNT`) es un error
  (`BomscanError::TooManyComponents`).
- El analizador de CycloneDX XML rechaza toda entrada que contenga `<!DOCTYPE` o
  `<!ENTITY` (sin distinguir mayúsculas), como defensa en profundidad además de
  `quick-xml`, que no expande entidades.
- `sanitize_component_name` elimina `../` y `..\` en un bucle hasta que el
  nombre es estable y quita una `/` o `\` inicial.
- `fuzz_drive` (oculto en la documentación) contiene un cuerpo por analizador.
  Los cuatro motores de fuzzing y la batería de totalidad de proptest llaman a
  estos cuerpos; cada cuerpo provoca un pánico a propósito si un nombre
  analizado aún contiene una secuencia de recorrido de directorios
  (`check_sanitized`).

### Comprobación de licencias

`license::check(components) -> Vec<LicenseIssue>` notifica tres tipos de
problema (`crates/bomscan-core/src/models.rs`): `CopyleftDetected`,
`UnknownLicense` y `MissingLicense`. La lista de copyleft es la constante
`COPYLEFT_LICENSES` (GPL, AGPL, LGPL, MPL-2.0, EUPL-1.2, CPAL-1.0, OSL-3.0 y
formas abreviadas habituales). Cualquier problema de licencia hace que el
análisis termine con el código 1 (véase [data-model](data-model.md)).

## Llamantes principales

- `commands::scan` y `commands::validate` en `crates/bomscan-cli/src/main.rs`.
- Los objetivos de fuzzing de `crates/bomscan-core/fuzz/`,
  `crates/bomscan-core/hfuzz/` y `crates/bomscan-core/afl/`, y
  `crates/bomscan-core/tests/proptest_parser.rs`.
- La prueba de rendimiento `crates/bomscan-core/benches/sbom.rs`.

## Cómo ampliarlo

Para añadir un formato de SBOM:

1. Añadir una variante de `SourceFormat` y su texto `Display` en
   `crates/bomscan-core/src/models.rs`.
2. Detectarlo en `detect_format` y añadir una rama del `match` en `parse_sbom`.
3. Escribir la función de análisis; llamar a `sanitize_component_name` sobre
   cada nombre.
4. Añadir un cuerpo `fuzz_drive` y un envoltorio test-fuzz `tf_*` y después un
   objetivo en cada espacio de trabajo de fuzzing (véase
   [testing-strategy](../concepts/testing-strategy.md)).

## Relacionado

- [data-model](data-model.md)
- [vuln-router](vuln-router.md)
- [testing-strategy](../concepts/testing-strategy.md)
