---
title: Stratégie de test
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

## Ce que c'est

Des tests par niveaux : des contrôles rapides à chaque push et à chaque *pull
request*, des contrôles lents chaque nuit. Le code réseau est testé avec des
serveurs locaux ou des transports préparés ; les tests qui ont besoin des vrais
services sont ignorés par défaut.

## Utilisation dans ce projet

### Chaque push sur `master` et chaque *pull request* (`.github/workflows/ci.yml`)

- `cargo fmt --check`, `cargo clippy -- -D warnings`.
- `cargo test --workspace --all-targets` et `cargo test --workspace --doc`.
- Durcissement ELF : les compilations de publication sont contrôlées pour PIE,
  Full RELRO et NX avec `scripts/verify_elf_hardening.sh`.
- Scripts shell : `bash -n`, `shellcheck -o all` et `bats` pour les scripts de
  `scripts/`, `test/` et `release/`.
- Tests de l'API avec Bruno contre un `bomscan-server` en cours d'exécution
  (`test/bruno/`).
- Tests Playwright des rapports HTML et CRA (`test/playwright/`).

### Chaque nuit à 02:17 UTC et à la demande (`.github/workflows/deep-testing.yml`)

| Tâche           | Ce qui s'exécute                                                                                                 |
| --------------- | ---------------------------------------------------------------------------------------------------------------- |
| `fuzz`          | cargo-fuzz, 15 minutes chacune : `cyclonedx_json`, `cyclonedx_xml`, `spdx_json`, `spdx_tag_value`, `output_path` |
| `fuzz-cli`      | cargo-fuzz, 15 minutes chacune : `sha256sums`, `versions`, `cli_parse`                                           |
| `fuzz-engines`  | compilations honggfuzz et AFL++ ; test-fuzz 8.1.1, 60 secondes par enveloppe                                     |
| `kani`          | `cargo kani` dans `crates/bomscan-core` (Kani 0.68.0)                                                            |
| `miri`          | `cargo +nightly miri test` pour `version::`, `license::`, `parser::`                                             |
| `proptest-long` | les trois suites proptest avec `PROPTEST_CASES=4096`                                                             |
| `mutants`       | `cargo mutants -p bomscan-core` ; échoue sous un score de 90 %                                                   |

### Modèles dans le code

- Fonctions `*_at` : chaque point d'entrée réseau ou `$HOME` a une variante qui
  reçoit l'URL ou le chemin, par exemple `osv::query_batch_at`,
  `nvd::query_batch_at`, `kev::fetch_kev_lookup_at`, `db::info_at`,
  `db::staleness_days_at`, `db::open_db_dir_in`. Les tests unitaires appellent
  ces variantes.
- `vuln::test_http` (`#[cfg(test)]` dans
  `crates/bomscan-core/src/vuln/mod.rs`) : un serveur HTTP/1.1 à un seul thread
  sur `127.0.0.1` qui sert des réponses préparées dans l'ordre. Les tests OSV,
  NVD et KEV l'utilisent.
- `crates/bomscan-core/tests/db_home.rs` contient un seul test, car il modifie
  `HOME`, qui est commun à tout le processus.
- `parser::fuzz_drive` : un corps par analyseur, partagé par cargo-fuzz,
  honggfuzz, AFL++, test-fuzz et `tests/proptest_parser.rs`.
- Tests en direct, ignorés par défaut :
  `crates/bomscan-cli/tests/known_answer_live.rs` (CVE connues auprès d'OSV, de
  la NVD et de KEV) et `crates/bomscan-cli/tests/updater_live.rs`.
- Contrôles sous forme de tests : `crates/bomscan-core/tests/capfs_boundary.rs`
  (voir [capfs](../entities/capfs.md)) et
  `crates/bomscan-cli/tests/self_update_is_mandatory.rs`.

### Tests de mutation

`.cargo/mutants.toml` utilise le profil `mutants` du `Cargo.toml` du workspace,
`nextest` et un multiplicateur de délai de 3. Il exclut les tests, les bancs
d'essai, les workspaces de fuzzing, le code `Display`/`Debug`, les `proofs::` de
Kani et les corps `fuzz_drive::`, que `cargo test` ne peut pas observer par
conception.

## Voir aussi

- [Séquences de test](../../../Test_Sequences.fr.md)
- [Guide du développeur](../../../Developer_Guide.fr.md)
- [CONTRIBUTING.md](../../../../CONTRIBUTING.md)
- [parser](../entities/parser.md)
- [version](../entities/version.md)
