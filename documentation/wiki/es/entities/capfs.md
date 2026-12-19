---
title: capfs (escritura de archivos basada en capacidades)
type: entity
paths:
  - crates/bomscan-core/src/capfs.rs
  - crates/bomscan-core/tests/capfs_boundary.rs
  - crates/bomscan-core/tests/test_path_security.rs
  - crates/bomscan-cli/tests/capfs_cli.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [security, cap-std, filesystem]
---

Todo archivo que escribe bomscan pasa por un `cap_std::fs::Dir`, de modo que un
componente `..`, una ruta absoluta o un enlace simbólico que sale del directorio
se rechaza en lugar de seguirse.

## Dónde

`crates/bomscan-core/src/capfs.rs`.

## Qué hace

- `open_ambient_dir(path)` es la frontera de confianza y la única función que
  llama a `cap_std::ambient_authority`. Se llama con un directorio que el
  usuario indicó, el directorio actual (`init`) o `$HOME` (la caché de la base
  de datos).
- `split_output_path(path)` divide una ruta de salida de la línea de órdenes en
  directorio padre y nombre de archivo sin tocar el sistema de archivos. El
  nombre es un único componente normal; `.`, `..`, raíces y rutas vacías se
  rechazan.
- `open_parent(path)` combina ambas.
- `write_from(dir, name, src, mode)` y `write_bytes(...)` escriben y sincronizan
  un archivo. `WriteMode::CreateNew` falla con un archivo existente en una sola
  llamada al sistema; `WriteMode::Replace` lo trunca.
- `replace_atomically(dir, name, src)` escribe un `cap_tempfile::TempFile`, lo
  sincroniza y lo renombra sobre `name`.

### Usuarios

| Llamante                 | Llamada                                |
| ------------------------ | -------------------------------------- |
| `bomscan init`           | `CreateNew`, o `Replace` con `--force` |
| `scan --badge`           | `open_parent`, `Replace`               |
| `db export`              | `open_parent`, `Replace`               |
| `db import`              | `replace_atomically` en `~/.bomscan`   |
| Creación de `~/.bomscan` | `open_db_dir_in`                       |

No cubierto: SQLite abre `vuln.db` por ruta, y el SBOM indicado en la línea de
órdenes se lee con autoridad ambiental.

## Cómo ampliarlo

- El código nuevo que escribe un archivo debe recibir un `&Dir` y usar estas
  funciones.
- `crates/bomscan-core/tests/capfs_boundary.rs` es una barrera sobre todos los
  `crates/*/src/**/*.rs`: `std::fs` solo en líneas con un comentario
  `// allow-std-fs: <reason>`, ningún asistente de escritura ambiental y
  `ambient_authority` solo en `capfs.rs`.
- Vectores de regresión: `crates/bomscan-core/tests/test_path_security.rs`,
  casos de extremo a extremo en `crates/bomscan-cli/tests/capfs_cli.rs` y el
  objetivo de fuzzing
  `crates/bomscan-core/fuzz/fuzz_targets/fuzz_output_path.rs`.

## Relacionado

- [local-database](local-database.md)
- [report](report.md)
- [cli](cli.md)
