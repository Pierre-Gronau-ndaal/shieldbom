# Carte du code

> Dernière reconstruction complète : 2026-12-19 @ 07aacbb

Carte du dépôt, répertoire par répertoire. Une puce renvoie à une page du wiki
quand il en existe une. La description de l'organisation destinée aux personnes
est [structure.md](../../../structure.md).

## Workspace Cargo (`Cargo.toml`)

Trois membres : `crates/bomscan-core`, `crates/bomscan-cli`,
`crates/bomscan-server`. Les versions partagées, le profil de publication
(`lto = "fat"`, `panic = "abort"`, `overflow-checks = true`) et le profil
`mutants` se trouvent dans le `Cargo.toml` du workspace. `Cargo.lock` est
versionné.

## crates/bomscan-core/

Crate de bibliothèque `bomscan-core` : tout sauf la ligne de commande.

- `src/lib.rs` : liste des modules.
- `src/models.rs`, `src/errors.rs` : [data-model](entities/data-model.md).
- `src/parser/` (`mod.rs`, `spdx.rs`, `cyclonedx.rs`) :
  [parser](entities/parser.md).
- `src/license/mod.rs` : contrôle des licences, voir
  [parser](entities/parser.md).
- `src/vuln/mod.rs`, `src/vuln/kev.rs` : [vuln-router](entities/vuln-router.md).
- `src/vuln/osv.rs` : [osv-client](entities/osv-client.md).
- `src/vuln/nvd.rs` : [nvd-client](entities/nvd-client.md).
- `src/db/mod.rs` : [local-database](entities/local-database.md).
- `src/report/` (`mod.rs`, `sarif.rs`, `html.rs`, `cra.rs`, `badge.rs`, deux
  modèles Tera) : [report](entities/report.md).
- `src/version.rs` : [version](entities/version.md).
- `src/capfs.rs` : [capfs](entities/capfs.md).
- `src/http.rs` : [http-tls](entities/http-tls.md).
- `tests/` : tests d'intégration et de propriétés (`capfs_boundary.rs`,
  `db_home.rs`, `proptest_license.rs`, `proptest_parser.rs`,
  `proptest_version.rs`, `test_path_security.rs`) ; voir
  [testing-strategy](concepts/testing-strategy.md).
- `benches/sbom.rs` : bancs d'essai criterion (`cargo bench -p bomscan-core`).
- `fuzz/`, `hfuzz/`, `afl/` : workspaces de fuzzing séparés pour cargo-fuzz,
  honggfuzz et AFL++, tous sur `parser::fuzz_drive` ; `fuzz/` contient aussi
  `fuzz_output_path` pour `capfs::split_output_path`.

## crates/bomscan-cli/

Paquet `bomscan` : le binaire `bomscan` et la bibliothèque `bomscan_cli`.

- `src/main.rs`, `src/cli.rs`, `src/init.rs`, `src/lib.rs` :
  [cli](entities/cli.md).
- `src/updater.rs` : [self-update](entities/self-update.md).
- `tests/` : tests de bout en bout du binaire (`capfs_cli.rs`,
  `offline_db_cli.rs`, `update_cli.rs`, `updater_transport.rs`,
  `self_update_is_mandatory.rs`) et les tests en direct ignorés
  (`known_answer_live.rs`, `updater_live.rs`).
- `fuzz/` : workspace cargo-fuzz (`fuzz_cli_parse`, `fuzz_sha256sums`,
  `fuzz_versions`).

## crates/bomscan-server/

Serveur d'API non publié : [server](entities/server.md).

- `src/main.rs` : démarrage, adresse d'écoute, fichier de base de données.
- `src/db.rs` : schéma et fonctions des clés d'API.
- `src/routes/` (`mod.rs`, `auth.rs`, `scans.rs`) : routes et gestionnaires.
- `src/errors.rs` : `ApiError` et sa correspondance HTTP.

## .github/workflows/

- `ci.yml` : formatage, Clippy, tests, durcissement ELF, scripts shell, Bruno,
  Playwright.
- `deep-testing.yml` : fuzzing, Kani, Miri, proptest long, cargo-mutants.
- `release.yml` : compilations de publication par cible.

Voir [testing-strategy](concepts/testing-strategy.md).

## .cargo/

- `config.toml` : options de durcissement ELF par cible Linux (PIE, Full RELRO,
  NX).
- `mutants.toml` : configuration de cargo-mutants.

## .githooks/

`pre-commit` et `hooks.env` : le contrôle de pré-commit versionné.

## test/

- `bruno/` : collection d'API Bruno pour `bomscan-server` (`health`, `auth`,
  `scans`) et `run.sh`.
- `playwright/` : tests dans le navigateur des rapports HTML et CRA, et
  `run.sh`.
- `fixtures/` : `vuln-db.sql` et `xss-probe.cdx.json`.

## examples/

Deux SBOM d'exemple d'un micrologiciel de passerelle fictif :
`smart-gateway-firmware.cdx.json` et `smart-gateway-firmware.spdx.json`.

## release/

Scripts de publication (`build_release_targets.sh`,
`verify_release_artifacts.sh`, `create_release_on_gitlab.sh`,
`create_release_on_crates.io.sh`, `release_pipeline.sh`), chacun avec un test
`.bats` et un README, ainsi que les binaires publiés et les fichiers de sommes
de contrôle.

## scripts/

`verify_elf_hardening.sh` avec son test `.bats`.

## csaf/

Avis de sécurité CSAF, un répertoire par avis sous `csaf/2026/`
(`bomscan-sa-2026-NNN.json` avec les fichiers de sommes de contrôle).

## documentation/

Documents destinés aux personnes ; le wiki y renvoie et ne les répète pas.

- `User_Guide.md`, `Administrator_Guide.md`, `Developer_Guide.md`,
  `Troubleshooting_Guide.md`, `Test_Sequences.md`, chacun en cinq langues.
- `arc42/` : documentation d'architecture (`en/01-...` à `en/12-...`).
- `owasp-asvs/`, `threat-model/`, `asd-ste100/` et les guides d'exploitation.
- `wiki/` : ce wiki.

## Fichiers à la racine

`README.md` (avec `LIESMICH.md`, `LISEZMOI.md`, `LEEME.md`, `LEGGIMI.md`),
`QUICKSTART.md` et ses traductions, `REFERENCE.md`, `CONTRIBUTING.md`,
`CHANGELOG.md`, `SECURITY.md`, `structure.md`, `deny.toml`, `typos.toml`,
`.mdformat.toml`, `.rumdl.toml`, `.markdownlint.yaml`.
