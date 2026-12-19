---
title: Estrategia de pruebas
type: concept
paths:
  - .github/workflows/ci.yml
  - .github/workflows/deep-testing.yml
  - .cargo/mutants.toml
  - crates/bomscan-core/src/vuln/mod.rs
  - crates/bomscan-core/src/parser/mod.rs
  - crates/bomscan-core/tests/
  - crates/bomscan-cli/tests/
  - crates/bomscan-core/fuzz/
  - crates/bomscan-core/hfuzz/
  - crates/bomscan-core/afl/
  - crates/bomscan-cli/fuzz/
  - test/bruno/
  - test/playwright/
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [testing, ci, fuzzing, kani, miri, mutants, proptest]
---

## Qué es

Pruebas por niveles: comprobaciones rápidas en cada push y en cada pull request,
comprobaciones lentas cada noche. El código de red se prueba contra servidores
locales o transportes simulados; las pruebas que necesitan los servicios reales
se ignoran por defecto.

## Cómo lo usa este proyecto

### En cada push a `master` y en cada pull request (`.github/workflows/ci.yml`)

- `cargo fmt --check`, `cargo clippy -- -D warnings`.
- `cargo test --workspace --all-targets` y `cargo test --workspace --doc`.
- Endurecimiento ELF: se comprueba en las compilaciones de publicación PIE, Full
  RELRO y NX con `scripts/verify_elf_hardening.sh`.
- Scripts de shell: `bash -n`, `shellcheck -o all` y `bats` para los scripts de
  `scripts/`, `test/` y `release/`.
- Pruebas de API de Bruno contra un `bomscan-server` en ejecución
  (`test/bruno/`).
- Pruebas de Playwright de los informes HTML y CRA (`test/playwright/`).

### Cada noche a las 02:17 UTC y bajo demanda (`.github/workflows/deep-testing.yml`)

| Job             | Qué se ejecuta                                                                                                   |
| --------------- | ---------------------------------------------------------------------------------------------------------------- |
| `fuzz`          | cargo-fuzz, 15 minutos cada uno: `cyclonedx_json`, `cyclonedx_xml`, `spdx_json`, `spdx_tag_value`, `output_path` |
| `fuzz-cli`      | cargo-fuzz, 15 minutos cada uno: `sha256sums`, `versions`, `cli_parse`                                           |
| `fuzz-engines`  | compilaciones de honggfuzz y AFL++; test-fuzz 8.1.1, 60 segundos por envoltorio                                  |
| `kani`          | `cargo kani` en `crates/bomscan-core` (Kani 0.68.0)                                                              |
| `miri`          | `cargo +nightly miri test` para `version::`, `license::`, `parser::`                                             |
| `proptest-long` | las tres suites de proptest con `PROPTEST_CASES=4096`                                                            |
| `mutants`       | `cargo mutants -p bomscan-core`; falla con una puntuación inferior al 90%                                        |

### Patrones en el código

- Funciones `*_at`: cada punto de entrada de red o de `$HOME` tiene una variante
  que recibe la URL o la ruta, por ejemplo `osv::query_batch_at`,
  `nvd::query_batch_at`, `kev::fetch_kev_lookup_at`, `db::info_at`,
  `db::staleness_days_at`, `db::open_db_dir_in`. Las pruebas unitarias llaman a
  estas.
- `vuln::test_http` (`#[cfg(test)]` en `crates/bomscan-core/src/vuln/mod.rs`):
  un servidor HTTP/1.1 de un solo hilo en `127.0.0.1` que sirve respuestas
  predefinidas en orden. Lo usan las pruebas de OSV, NVD y KEV.
- `crates/bomscan-core/tests/db_home.rs` contiene una sola prueba, porque
  modifica `HOME`, que es común a todo el proceso.
- `parser::fuzz_drive`: un cuerpo por analizador, compartido por cargo-fuzz,
  honggfuzz, AFL++, test-fuzz y `tests/proptest_parser.rs`.
- Pruebas en vivo, ignoradas por defecto:
  `crates/bomscan-cli/tests/known_answer_live.rs` (CVE conocidos contra OSV, NVD
  y KEV) y `crates/bomscan-cli/tests/updater_live.rs`.
- Barreras en forma de pruebas: `crates/bomscan-core/tests/capfs_boundary.rs`
  (véase [capfs](../entities/capfs.md)) y
  `crates/bomscan-cli/tests/self_update_is_mandatory.rs`.

### Pruebas de mutación

`.cargo/mutants.toml` usa el perfil `mutants` del `Cargo.toml` del workspace,
`nextest`, un multiplicador de tiempo límite de 3, y excluye las pruebas, los
benchmarks, los workspaces de fuzzing, el código `Display`/`Debug`, las
`proofs::` de Kani y los cuerpos de `fuzz_drive::`, que `cargo test` no puede
observar por diseño.

## Relacionado

- [Secuencias de prueba](../../../Test_Sequences.es.md)
- [Guía del desarrollador](../../../Developer_Guide.es.md)
- [CONTRIBUTING.md](../../../../CONTRIBUTING.md)
- [parser](../entities/parser.md)
- [version](../entities/version.md)
