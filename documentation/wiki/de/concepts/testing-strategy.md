---
title: Teststrategie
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

## Was es ist

Tests in Stufen: schnelle Prüfungen bei jedem Push und Pull Request, langsame
Prüfungen jede Nacht. Netzwerkcode wird gegen lokale Server oder vorbereitete
Transporte getestet; Tests, die die echten Dienste brauchen, sind standardmäßig
ignoriert.

## Wie dieses Projekt es nutzt

### Jeder Push auf `master` und jeder Pull Request (`.github/workflows/ci.yml`)

- `cargo fmt --check`, `cargo clippy -- -D warnings`.
- `cargo test --workspace --all-targets` und `cargo test --workspace --doc`.
- ELF-Härtung: Release-Builds werden mit `scripts/verify_elf_hardening.sh` auf
  PIE, Full RELRO und NX geprüft.
- Shell-Skripte: `bash -n`, `shellcheck -o all` und `bats` für die Skripte in
  `scripts/`, `test/` und `release/`.
- Bruno-API-Tests gegen einen laufenden `bomscan-server` (`test/bruno/`).
- Playwright-Tests der HTML- und CRA-Berichte (`test/playwright/`).

### Jede Nacht um 02:17 UTC und auf Anforderung (`.github/workflows/deep-testing.yml`)

| Job             | Was läuft                                                                                                  |
| --------------- | ---------------------------------------------------------------------------------------------------------- |
| `fuzz`          | cargo-fuzz, je 15 Minuten: `cyclonedx_json`, `cyclonedx_xml`, `spdx_json`, `spdx_tag_value`, `output_path` |
| `fuzz-cli`      | cargo-fuzz, je 15 Minuten: `sha256sums`, `versions`, `cli_parse`                                           |
| `fuzz-engines`  | Builds von honggfuzz und AFL++; test-fuzz 8.1.1, 60 Sekunden je Wrapper                                    |
| `kani`          | `cargo kani` in `crates/bomscan-core` (Kani 0.68.0)                                                        |
| `miri`          | `cargo +nightly miri test` für `version::`, `license::`, `parser::`                                        |
| `proptest-long` | die drei Proptest-Suites mit `PROPTEST_CASES=4096`                                                         |
| `mutants`       | `cargo mutants -p bomscan-core`; schlägt unter einem Score von 90% fehl                                    |

### Muster im Code

- `*_at`-Funktionen: Jeder Einstiegspunkt für Netzwerk oder `$HOME` hat eine
  Variante, die die URL oder den Pfad nimmt, zum Beispiel `osv::query_batch_at`,
  `nvd::query_batch_at`, `kev::fetch_kev_lookup_at`, `db::info_at`,
  `db::staleness_days_at`, `db::open_db_dir_in`. Die Unit-Tests rufen diese auf.
- `vuln::test_http` (`#[cfg(test)]` in `crates/bomscan-core/src/vuln/mod.rs`):
  ein HTTP/1.1-Server mit einem Thread auf `127.0.0.1`, der vorbereitete
  Antworten der Reihe nach ausliefert. Die Tests für OSV, NVD und KEV nutzen
  ihn.
- `crates/bomscan-core/tests/db_home.rs` enthält einen einzigen Test, weil er
  `HOME` ändert, das für den ganzen Prozess gilt.
- `parser::fuzz_drive`: ein Rumpf je Parser, gemeinsam genutzt von cargo-fuzz,
  honggfuzz, AFL++, test-fuzz und `tests/proptest_parser.rs`.
- Live-Tests, standardmäßig ignoriert:
  `crates/bomscan-cli/tests/known_answer_live.rs` (bekannte CVEs gegen OSV, NVD
  und KEV) und `crates/bomscan-cli/tests/updater_live.rs`.
- Gates als Tests: `crates/bomscan-core/tests/capfs_boundary.rs` (siehe
  [capfs](../entities/capfs.md)) und
  `crates/bomscan-cli/tests/self_update_is_mandatory.rs`.

### Mutationstests

`.cargo/mutants.toml` nutzt das Profil `mutants` aus der Workspace-`Cargo.toml`,
`nextest`, einen Timeout-Multiplikator von 3 und nimmt Tests, Benchmarks,
Fuzz-Workspaces, `Display`/`Debug`-Code, die Kani-`proofs::` und die
`fuzz_drive::`-Rümpfe aus, die `cargo test` konstruktionsbedingt nicht
beobachten kann.

## Verwandte Seiten

- [Testsequenzen](../../../Test_Sequences.de.md)
- [Entwicklerhandbuch](../../../Developer_Guide.de.md)
- [CONTRIBUTING.md](../../../../CONTRIBUTING.md)
- [parser](../entities/parser.md)
- [version](../entities/version.md)
