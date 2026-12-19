---
title: Base de datos local de vulnerabilidades
type: entity
paths:
  - crates/bomscan-core/src/db/mod.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [db, sqlite, offline, schema]
---

La instantánea SQLite en `~/.bomscan/vuln.db` que gestiona `bomscan db` y que
lee `scan --offline`.

## Dónde

`crates/bomscan-core/src/db/mod.rs`. Puntos de entrada públicos:
`default_db_path`, `update`, `info`, `staleness_days`, `export`, `import`,
`lookup_offline`, `lookup_offline_with_path` y `SCHEMA_VERSION`.

## Qué hace

### Ubicación

`default_db_path` es `$HOME/.bomscan/vuln.db`; falla cuando `HOME` no está
definida. El directorio se crea mediante [capfs](capfs.md) (`open_db_dir`).
Después SQLite abre el archivo por ruta, porque `rusqlite` no admite un
`cap_std::Dir`. Cada conexión espera hasta 30 segundos por un bloqueo
(`BUSY_TIMEOUT`).

### Versión 2 del esquema

La versión se guarda en `PRAGMA user_version`:

| Versión | Significado                                                                 |
| ------- | --------------------------------------------------------------------------- |
| 0       | Ninguna versión registrada: bomscan 0.3.8 y anteriores, o un archivo nuevo. |
| 1       | Nunca se escribe; reservada para la disposición sin versión.                |
| 2       | Añade la columna `ranges` y la tabla `coverage`.                            |

Una base de datos con una versión superior se rechaza (`check_schema_version`).
`init_schema` crea o migra el esquema en una sola transacción. Los lectores
(`open_db_read`) no migran: una base de datos antigua se lee tal cual, y
`lookup_offline_with_path` usa un valor `ranges` vacío cuando falta la columna.

Tablas: `vulnerabilities` (única por `id` y `purl`), `metadata` (clave y valor,
por ejemplo `last_updated`) y `coverage` (una fila por paquete semilla: último
éxito, último intento, último error).

### `update`

- Consulta OSV.dev para cada uno de los 16 `SEED_PACKAGES` (paquetes de Cargo,
  PyPI, npm, Maven y Go), cada uno hasta su última página de resultados, con un
  máximo de `MAX_PAGES` (10).
- Escribe los avisos, las filas de cobertura y los metadatos en una sola
  transacción (`store_update`).
- `last_updated` solo avanza cuando todos los paquetes se obtuvieron por
  completo, de modo que una actualización incompleta no reinicia la comprobación
  de antigüedad.
- Devuelve `UpdateReport`; `is_complete()` es falso cuando falló algún paquete.
  La CLI sale entonces con el código 2.

### `info`, `staleness_days`

`info` muestra la ubicación, los recuentos y un resumen de cobertura ("N of M
fetched completely in the last attempt" y los paquetes fallidos).
`staleness_days` devuelve la antigüedad de `last_updated` en días, o `None`.

### `export`, `import`

- `export(output)` copia la base de datos mediante una capacidad para el
  directorio de salida (`capfs::open_parent`, `WriteMode::Replace`).
- `import(source)` comprueba que el archivo es una base de datos SQLite con una
  versión de esquema legible y las tablas esperadas (`validate_bomscan_db`) y
  después sustituye `vuln.db` de forma atómica (`capfs::replace_atomically`). Un
  análisis que se ejecute al mismo tiempo ve el archivo antiguo o el nuevo,
  nunca una copia parcial.

### Consulta sin conexión

- Un componente con PURL coincide con las filas cuyo `purl` es igual al PURL del
  paquete (en minúsculas) o empieza por él seguido de `@`, `?` o `#`. No es una
  coincidencia de prefijo con `LIKE`, de modo que `pkg:cargo/serde` no coincide
  con `pkg:cargo/serde_json`.
- Los nombres de PyPI se normalizan como hace PEP 503 (`match_key`).
- Solo un componente sin PURL recurre al nombre del paquete.
- `is_version_affected` decide por fila: una versión de la lista está afectada;
  una versión dentro de un intervalo `SEMVER` o `ECOSYSTEM` está afectada; «no
  afectada» requiere una lista de versiones o intervalos `SEMVER` que excluyan
  todos la versión. Los intervalos `ECOSYSTEM` nunca descartan una versión. Todo
  lo demás se notifica.
- `range_contains` recorre los eventos de OSV: `introduced` abre, `fixed` cierra
  (exclusivo), `last_affected` cierra (inclusivo).

## Cómo ampliarlo

- Un cambio de esquema necesita un `SCHEMA_VERSION` nuevo, un paso de migración
  dentro de `init_schema` y una ruta de lectura para archivos antiguos en
  `lookup_offline_with_path`.
- Las funciones que leen `$HOME` se prueban en
  `crates/bomscan-core/tests/db_home.rs` (una prueba por binario, porque `HOME`
  es común a todo el proceso); las variantes basadas en ruta (`info_at`,
  `staleness_days_at`, `open_db_dir_in`) llevan las pruebas unitarias.

## Relacionado

- [offline-mode](../concepts/offline-mode.md)
- [osv-client](osv-client.md)
- [capfs](capfs.md)
- [Guía de administración](../../../Administrator_Guide.es.md)
