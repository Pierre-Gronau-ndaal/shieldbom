---
title: Punto de entrada de la CLI
type: entity
paths:
  - crates/bomscan-cli/src/main.rs
  - crates/bomscan-cli/src/cli.rs
  - crates/bomscan-cli/src/init.rs
  - crates/bomscan-cli/src/lib.rs
  - crates/bomscan-cli/Cargo.toml
status: current
verified_commit: f5af823
created: 2026-12-19
updated: 2026-12-19
tags: [cli, clap, scan, init]
---

El binario `bomscan`: el análisis de argumentos, las órdenes `scan`, `validate`,
`db`, `init` y `version`, y los códigos de salida.

## Dónde

- `crates/bomscan-cli/src/main.rs`: `main`, `run_update` y el módulo `commands`
  con una función por orden.
- `crates/bomscan-cli/src/cli.rs`: las definiciones de clap (`Cli`, `Commands`,
  `ScanArgs`, `DbCommands`, `InitArgs`) y sus pruebas.
- `crates/bomscan-cli/src/init.rs`: `bomscan init`.
- `crates/bomscan-cli/src/lib.rs`: el objetivo de biblioteca `bomscan_cli`, que
  expone `cli` y `updater` para que las pruebas, proptest y los objetivos de
  fuzzing puedan alcanzarlos.
- El paquete se llama `bomscan`; `Cargo.toml` contiene también los metadatos de
  `cargo-binstall`.

## Qué hace

- El asignador global es `mimalloc` en modo seguro. El registro usa
  `tracing-subscriber` con filtros al estilo de `RUST_LOG` (`EnvFilter`).
- `--check-update` y `--self-update` se tratan primero y terminan el proceso
  (véase [self-update](self-update.md)). Sin suborden se muestra la ayuda y se
  sale con el código 2.

### `scan`

1. `--sync` sin clave de API es un error.
2. Con `--offline`: la base de datos es `--db PATH`, o `db::default_db_path()`
   sin la opción. Una base de datos de 30 días o más detiene el análisis con el
   código de salida 2, salvo que se indique `--allow-stale`; con 7 días o más se
   emite una advertencia (`db::staleness_days_of`). `--db` sin `--offline` es un
   error de uso de clap (`requires = "offline"`).
3. `parser::parse_sbom`; un error de análisis sintáctico o cero componentes
   termina con el código 2.
4. En línea: `vuln::match_vulnerabilities(components, --nvd)`. Sin conexión:
   `vuln::match_offline_with_path` sobre la misma base de datos. Las lagunas se
   muestran en stderr como "SCAN INCOMPLETE".
5. `license::check` y después `AnalysisReport::new(...)` con las lagunas, el
   indicador sin conexión y la lista de no verificados.
6. `report::render_with_product` en el `--format` elegido. Para `cra`, una
   advertencia nombra los indicadores de producto que faltan.
7. Opcionalmente `--badge <path>` y `--sync` (POST a `<server>/api/v1/scans` con
   una clave Bearer; `--server` vale por defecto `https://api.shieldbom.com`,
   variable de entorno `BOMSCAN_SERVER_URL`; la clave viene de `--api-key` o de
   `BOMSCAN_API_KEY`).
8. Salida con `AnalysisReport::exit_code(--severity)`; el umbral por defecto es
   `medium`.

### Otras órdenes

- `validate <file>`: solo análisis sintáctico; salida 0 o 2.
- `db update | info | export <output> | import <file>`: véase
  [local-database](local-database.md). Un `db update` incompleto termina con el
  código 2.
- `init [--ci github|gitlab|none] [--force] [-y]`: escribe `bomscan.toml` y,
  para `github`, `.github/workflows/bomscan.yml`; para `gitlab`,
  `gitlab-bomscan.yml`. Las escrituras pasan por [capfs](capfs.md) en el
  directorio actual; un archivo existente es un error sin `--force`.
- `version`: muestra `bomscan <version>`.

## Advertencias

- `--db` se analizaba pero nunca se leía hasta f5af823 (deuda arc42 D1); las
  pruebas de `crates/bomscan-cli/tests/offline_db_cli.rs` lo cubren ahora.

## Cómo ampliarlo

- Una opción nueva va en `cli.rs`; las pruebas unitarias de ese archivo
  comprueban la definición de clap (`Cli::command().debug_assert()`) y el texto
  de ayuda.
- Una orden nueva necesita una variante de `Commands`, una rama del `match` en
  `main` y una función en `commands`.
- Las pruebas de extremo a extremo de la línea de órdenes están en
  `crates/bomscan-cli/tests/`.
- Objetivos de fuzzing para el analizador de la línea de órdenes y los
  asistentes de actualización: `crates/bomscan-cli/fuzz/fuzz_targets/`
  (`fuzz_cli_parse`, `fuzz_sha256sums`, `fuzz_versions`).

## Relacionado

- [self-update](self-update.md)
- [report](report.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [Guía del usuario](../../../User_Guide.es.md)
- [REFERENCE.md](../../../../REFERENCE.md)
