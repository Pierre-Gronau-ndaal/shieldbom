---
title: Strategia di test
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

## Che cos'è

Test a livelli: controlli rapidi a ogni push e pull request, controlli lenti
ogni notte. Il codice di rete viene testato con server locali o trasporti con
risposte predefinite; i test che richiedono i servizi reali sono ignorati per
impostazione predefinita.

## Come lo usa questo progetto

### A ogni push su `master` e a ogni pull request (`.github/workflows/ci.yml`)

- `cargo fmt --check`, `cargo clippy -- -D warnings`.
- `cargo test --workspace --all-targets` e `cargo test --workspace --doc`.
- Irrobustimento ELF: le build di release vengono verificate per PIE, Full RELRO
  e NX con `scripts/verify_elf_hardening.sh`.
- Script di shell: `bash -n`, `shellcheck -o all` e `bats` per gli script in
  `scripts/`, `test/` e `release/`.
- Test dell'API con Bruno contro un `bomscan-server` in esecuzione
  (`test/bruno/`).
- Test Playwright dei rapporti HTML e CRA (`test/playwright/`).

### Ogni notte alle 02:17 UTC e su richiesta (`.github/workflows/deep-testing.yml`)

| Job             | Che cosa viene eseguito                                                                                         |
| --------------- | --------------------------------------------------------------------------------------------------------------- |
| `fuzz`          | cargo-fuzz, 15 minuti ciascuno: `cyclonedx_json`, `cyclonedx_xml`, `spdx_json`, `spdx_tag_value`, `output_path` |
| `fuzz-cli`      | cargo-fuzz, 15 minuti ciascuno: `sha256sums`, `versions`, `cli_parse`                                           |
| `fuzz-engines`  | build di honggfuzz e AFL++; test-fuzz 8.1.1, 60 secondi per wrapper                                             |
| `kani`          | `cargo kani` in `crates/bomscan-core` (Kani 0.68.0)                                                             |
| `miri`          | `cargo +nightly miri test` per `version::`, `license::`, `parser::`                                             |
| `proptest-long` | le tre suite proptest con `PROPTEST_CASES=4096`                                                                 |
| `mutants`       | `cargo mutants -p bomscan-core`; fallisce con un punteggio inferiore al 90%                                     |

### Pattern nel codice

- Funzioni `*_at`: ogni punto di ingresso verso la rete o verso `$HOME` ha una
  variante che riceve l'URL o il percorso, per esempio `osv::query_batch_at`,
  `nvd::query_batch_at`, `kev::fetch_kev_lookup_at`, `db::info_at`,
  `db::staleness_days_at`, `db::open_db_dir_in`. I test unitari chiamano queste
  varianti.
- `vuln::test_http` (`#[cfg(test)]` in `crates/bomscan-core/src/vuln/mod.rs`):
  un server HTTP/1.1 a un solo thread su `127.0.0.1` che fornisce in ordine
  risposte predefinite. I test di OSV, NVD e KEV lo usano.
- `crates/bomscan-core/tests/db_home.rs` contiene un solo test, perché modifica
  `HOME`, che vale per l'intero processo.
- `parser::fuzz_drive`: un corpo per ogni parser, condiviso da cargo-fuzz,
  honggfuzz, AFL++, test-fuzz e `tests/proptest_parser.rs`.
- Test dal vivo, ignorati per impostazione predefinita:
  `crates/bomscan-cli/tests/known_answer_live.rs` (CVE note contro OSV, NVD e
  KEV) e `crates/bomscan-cli/tests/updater_live.rs`.
- Controlli sotto forma di test: `crates/bomscan-core/tests/capfs_boundary.rs`
  (vedere [capfs](../entities/capfs.md)) e
  `crates/bomscan-cli/tests/self_update_is_mandatory.rs`.

### Test di mutazione

`.cargo/mutants.toml` usa il profilo `mutants` del `Cargo.toml` del workspace,
`nextest`, un moltiplicatore di timeout pari a 3, ed esclude i test, i
benchmark, i workspace di fuzzing, il codice `Display`/`Debug`, le dimostrazioni
Kani `proofs::` e i corpi `fuzz_drive::`, che `cargo test` per costruzione non
può osservare.

## Correlati

- [Sequenze di test](../../../Test_Sequences.it.md)
- [Guida per gli sviluppatori](../../../Developer_Guide.it.md)
- [CONTRIBUTING.md](../../../../CONTRIBUTING.md)
- [parser](../entities/parser.md)
- [version](../entities/version.md)
