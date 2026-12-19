# Mappa del codice

> Ultima ricostruzione completa: 2026-12-19 @ 07aacbb

Mappa del repository, directory per directory. Una voce rimanda a una pagina del
wiki, dove esiste. La descrizione della struttura per le persone si trova in
[structure.md](../../../structure.md).

## Workspace Cargo (`Cargo.toml`)

Tre membri: `crates/bomscan-core`, `crates/bomscan-cli`,
`crates/bomscan-server`. Le versioni comuni, il profilo di release
(`lto = "fat"`, `panic = "abort"`, `overflow-checks = true`) e il profilo
`mutants` si trovano nel `Cargo.toml` del workspace. `Cargo.lock` è sotto
controllo di versione.

## crates/bomscan-core/

Crate di libreria `bomscan-core`: tutto tranne la riga di comando.

- `src/lib.rs`: elenco dei moduli.
- `src/models.rs`, `src/errors.rs`: [data-model](entities/data-model.md).
- `src/parser/` (`mod.rs`, `spdx.rs`, `cyclonedx.rs`):
  [parser](entities/parser.md).
- `src/license/mod.rs`: verifica delle licenze, vedere
  [parser](entities/parser.md).
- `src/vuln/mod.rs`, `src/vuln/kev.rs`: [vuln-router](entities/vuln-router.md).
- `src/vuln/osv.rs`: [osv-client](entities/osv-client.md).
- `src/vuln/nvd.rs`: [nvd-client](entities/nvd-client.md).
- `src/db/mod.rs`: [local-database](entities/local-database.md).
- `src/report/` (`mod.rs`, `sarif.rs`, `html.rs`, `cra.rs`, `badge.rs`, due
  template Tera): [report](entities/report.md).
- `src/version.rs`: [version](entities/version.md).
- `src/capfs.rs`: [capfs](entities/capfs.md).
- `src/http.rs`: [http-tls](entities/http-tls.md).
- `tests/`: test di integrazione e di proprietà (`capfs_boundary.rs`,
  `db_home.rs`, `proptest_license.rs`, `proptest_parser.rs`,
  `proptest_version.rs`, `test_path_security.rs`); vedere
  [testing-strategy](concepts/testing-strategy.md).
- `benches/sbom.rs`: benchmark criterion (`cargo bench -p bomscan-core`).
- `fuzz/`, `hfuzz/`, `afl/`: workspace di fuzzing separati per cargo-fuzz,
  honggfuzz e AFL++, tutti basati su `parser::fuzz_drive`; `fuzz/` contiene
  anche `fuzz_output_path` per `capfs::split_output_path`.

## crates/bomscan-cli/

Pacchetto `bomscan`: il binario `bomscan` e la libreria `bomscan_cli`.

- `src/main.rs`, `src/cli.rs`, `src/init.rs`, `src/lib.rs`:
  [cli](entities/cli.md).
- `src/updater.rs`: [self-update](entities/self-update.md).
- `tests/`: test end-to-end del binario (`capfs_cli.rs`, `offline_db_cli.rs`,
  `update_cli.rs`, `updater_transport.rs`, `self_update_is_mandatory.rs`) e i
  test dal vivo ignorati (`known_answer_live.rs`, `updater_live.rs`).
- `fuzz/`: workspace di cargo-fuzz (`fuzz_cli_parse`, `fuzz_sha256sums`,
  `fuzz_versions`).

## crates/bomscan-server/

Server API non pubblicato: [server](entities/server.md).

- `src/main.rs`: avvio, indirizzo di ascolto, file di database.
- `src/db.rs`: schema e funzioni per le chiavi API.
- `src/routes/` (`mod.rs`, `auth.rs`, `scans.rs`): route e gestori.
- `src/errors.rs`: `ApiError` e la sua corrispondenza con gli stati HTTP.

## .github/workflows/

- `ci.yml`: formattazione, Clippy, test, irrobustimento ELF, script di shell,
  Bruno, Playwright.
- `deep-testing.yml`: fuzzing, Kani, Miri, proptest lungo, cargo-mutants.
- `release.yml`: build di release per ogni target.

Vedere [testing-strategy](concepts/testing-strategy.md).

## .cargo/

- `config.toml`: opzioni di irrobustimento ELF per ogni target Linux (PIE, Full
  RELRO, NX).
- `mutants.toml`: configurazione di cargo-mutants.

## .githooks/

`pre-commit` e `hooks.env`: il controllo di pre-commit sotto controllo di
versione.

## test/

- `bruno/`: collezione API di Bruno per `bomscan-server` (`health`, `auth`,
  `scans`) e `run.sh`.
- `playwright/`: test nel browser dei rapporti HTML e CRA e `run.sh`.
- `fixtures/`: `vuln-db.sql` e `xss-probe.cdx.json`.

## examples/

Due SBOM di esempio per il firmware di un gateway fittizio:
`smart-gateway-firmware.cdx.json` e `smart-gateway-firmware.spdx.json`.

## release/

Script di release (`build_release_targets.sh`, `verify_release_artifacts.sh`,
`create_release_on_gitlab.sh`, `create_release_on_crates.io.sh`,
`release_pipeline.sh`), ognuno con un test `.bats` e un README, più i binari
pubblicati e i file dei checksum.

## scripts/

`verify_elf_hardening.sh` con il suo test `.bats`.

## csaf/

Avvisi di sicurezza CSAF, una directory per avviso sotto `csaf/2026/`
(`bomscan-sa-2026-NNN.json` con i file dei checksum).

## documentation/

Documenti per le persone; il wiki rimanda a essi e non li ripete.

- `User_Guide.md`, `Administrator_Guide.md`, `Developer_Guide.md`,
  `Troubleshooting_Guide.md`, `Test_Sequences.md`, ciascuno in cinque lingue.
- `arc42/`: documentazione dell'architettura (da `en/01-...` a `en/12-...`).
- `owasp-asvs/`, `threat-model/`, `asd-ste100/` e le guide operative.
- `wiki/`: questo wiki.

## File nella radice

`README.md` (con `LIESMICH.md`, `LISEZMOI.md`, `LEEME.md`, `LEGGIMI.md`),
`QUICKSTART.md` e le sue traduzioni, `REFERENCE.md`, `CONTRIBUTING.md`,
`CHANGELOG.md`, `SECURITY.md`, `structure.md`, `deny.toml`, `typos.toml`,
`.mdformat.toml`, `.rumdl.toml`, `.markdownlint.yaml`.
