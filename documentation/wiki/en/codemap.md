# Codemap

> Last full rebuild: 2026-12-19 @ 07aacbb

Directory-by-directory map of the repository. A bullet links to a wiki page
where one exists. The human-facing layout description is
[structure.md](../../../structure.md).

## Cargo workspace (`Cargo.toml`)

Three members: `crates/bomscan-core`, `crates/bomscan-cli`,
`crates/bomscan-server`. Shared versions and the release profile (`lto = "fat"`,
`panic = "abort"`, `overflow-checks = true`) and the `mutants` profile live in
the workspace `Cargo.toml`. `Cargo.lock` is committed.

## crates/bomscan-core/

Library crate `bomscan-core`: everything except the command line.

- `src/lib.rs`: module list.
- `src/models.rs`, `src/errors.rs`: [data-model](entities/data-model.md).
- `src/parser/` (`mod.rs`, `spdx.rs`, `cyclonedx.rs`):
  [parser](entities/parser.md).
- `src/license/mod.rs`: license check, see [parser](entities/parser.md).
- `src/vuln/mod.rs`, `src/vuln/kev.rs`: [vuln-router](entities/vuln-router.md).
- `src/vuln/osv.rs`: [osv-client](entities/osv-client.md).
- `src/vuln/nvd.rs`: [nvd-client](entities/nvd-client.md).
- `src/db/mod.rs`: [local-database](entities/local-database.md).
- `src/report/` (`mod.rs`, `sarif.rs`, `html.rs`, `cra.rs`, `badge.rs`, two Tera
  templates): [report](entities/report.md).
- `src/version.rs`: [version](entities/version.md).
- `src/capfs.rs`: [capfs](entities/capfs.md).
- `src/http.rs`: [http-tls](entities/http-tls.md).
- `tests/`: integration and property tests (`capfs_boundary.rs`, `db_home.rs`,
  `proptest_license.rs`, `proptest_parser.rs`, `proptest_version.rs`,
  `test_path_security.rs`); see
  [testing-strategy](concepts/testing-strategy.md).
- `benches/sbom.rs`: criterion benchmarks (`cargo bench -p bomscan-core`).
- `fuzz/`, `hfuzz/`, `afl/`: separate fuzz workspaces for cargo-fuzz, honggfuzz
  and AFL++, all over `parser::fuzz_drive`; `fuzz/` also has `fuzz_output_path`
  for `capfs::split_output_path`.

## crates/bomscan-cli/

Package `bomscan`: the binary `bomscan` and the library `bomscan_cli`.

- `src/main.rs`, `src/cli.rs`, `src/init.rs`, `src/lib.rs`:
  [cli](entities/cli.md).
- `src/updater.rs`: [self-update](entities/self-update.md).
- `tests/`: end-to-end tests of the binary (`capfs_cli.rs`, `offline_db_cli.rs`,
  `update_cli.rs`, `updater_transport.rs`, `self_update_is_mandatory.rs`) and
  the ignored live tests (`known_answer_live.rs`, `updater_live.rs`).
- `fuzz/`: cargo-fuzz workspace (`fuzz_cli_parse`, `fuzz_sha256sums`,
  `fuzz_versions`).

## crates/bomscan-server/

Unpublished API server: [server](entities/server.md).

- `src/main.rs`: start-up, bind address, database file.
- `src/db.rs`: schema and API key functions.
- `src/routes/` (`mod.rs`, `auth.rs`, `scans.rs`): routes and handlers.
- `src/errors.rs`: `ApiError` and its HTTP mapping.

## .github/workflows/

- `ci.yml`: format, Clippy, tests, ELF hardening, shell scripts, Bruno,
  Playwright.
- `deep-testing.yml`: fuzzing, Kani, Miri, long proptest, cargo-mutants.
- `release.yml`: release builds per target.

See [testing-strategy](concepts/testing-strategy.md).

## .cargo/

- `config.toml`: ELF hardening flags per Linux target (PIE, Full RELRO, NX).
- `mutants.toml`: cargo-mutants configuration.

## .githooks/

`pre-commit` and `hooks.env`: the versioned pre-commit gate.

## test/

- `bruno/`: Bruno API collection for `bomscan-server` (`health`, `auth`,
  `scans`) and `run.sh`.
- `playwright/`: browser tests of the HTML and CRA reports and `run.sh`.
- `fixtures/`: `vuln-db.sql` and `xss-probe.cdx.json`.

## examples/

Two sample SBOMs of a fictional gateway firmware:
`smart-gateway-firmware.cdx.json` and `smart-gateway-firmware.spdx.json`.

## release/

Release scripts (`build_release_targets.sh`, `verify_release_artifacts.sh`,
`create_release_on_gitlab.sh`, `create_release_on_crates.io.sh`,
`release_pipeline.sh`), each with a `.bats` test and a README, plus published
binaries and checksum files.

## scripts/

`verify_elf_hardening.sh` with its `.bats` test.

## csaf/

CSAF security advisories, one directory per advisory under `csaf/2026/`
(`bomscan-sa-2026-NNN.json` with checksum files).

## documentation/

Human-facing documents; the wiki links to them and does not repeat them.

- `User_Guide.md`, `Administrator_Guide.md`, `Developer_Guide.md`,
  `Troubleshooting_Guide.md`, `Test_Sequences.md`, each in five languages.
- `arc42/`: architecture documentation (`en/01-...` to `en/12-...`).
- `owasp-asvs/`, `threat-model/`, `asd-ste100/`, and the operations guides.
- `wiki/`: this wiki.

## Root files

`README.md` (with `LIESMICH.md`, `LISEZMOI.md`, `LEEME.md`, `LEGGIMI.md`),
`QUICKSTART.md` and its translations, `REFERENCE.md`, `CONTRIBUTING.md`,
`CHANGELOG.md`, `SECURITY.md`, `structure.md`, `deny.toml`, `typos.toml`,
`.mdformat.toml`, `.rumdl.toml`, `.markdownlint.yaml`.
