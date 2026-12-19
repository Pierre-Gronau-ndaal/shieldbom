# Code-Landkarte

> Letzter vollständiger Neuaufbau: 2026-12-19 @ 07aacbb

Landkarte des Repositorys, Verzeichnis für Verzeichnis. Ein Listenpunkt verlinkt
auf eine Wiki-Seite, wo es eine gibt. Die Beschreibung des Aufbaus für Menschen
steht in [structure.md](../../../structure.md).

## Cargo-Workspace (`Cargo.toml`)

Drei Mitglieder: `crates/bomscan-core`, `crates/bomscan-cli`,
`crates/bomscan-server`. Gemeinsame Versionen, das Release-Profil
(`lto = "fat"`, `panic = "abort"`, `overflow-checks = true`) und das Profil
`mutants` stehen in der Workspace-`Cargo.toml`. `Cargo.lock` ist eingecheckt.

## crates/bomscan-core/

Bibliotheks-Crate `bomscan-core`: alles außer der Kommandozeile.

- `src/lib.rs`: Modulliste.
- `src/models.rs`, `src/errors.rs`: [data-model](entities/data-model.md).
- `src/parser/` (`mod.rs`, `spdx.rs`, `cyclonedx.rs`):
  [parser](entities/parser.md).
- `src/license/mod.rs`: Lizenzprüfung, siehe [parser](entities/parser.md).
- `src/vuln/mod.rs`, `src/vuln/kev.rs`: [vuln-router](entities/vuln-router.md).
- `src/vuln/osv.rs`: [osv-client](entities/osv-client.md).
- `src/vuln/nvd.rs`: [nvd-client](entities/nvd-client.md).
- `src/db/mod.rs`: [local-database](entities/local-database.md).
- `src/report/` (`mod.rs`, `sarif.rs`, `html.rs`, `cra.rs`, `badge.rs`, zwei
  Tera-Vorlagen): [report](entities/report.md).
- `src/version.rs`: [version](entities/version.md).
- `src/capfs.rs`: [capfs](entities/capfs.md).
- `src/http.rs`: [http-tls](entities/http-tls.md).
- `tests/`: Integrations- und Property-Tests (`capfs_boundary.rs`, `db_home.rs`,
  `proptest_license.rs`, `proptest_parser.rs`, `proptest_version.rs`,
  `test_path_security.rs`); siehe
  [testing-strategy](concepts/testing-strategy.md).
- `benches/sbom.rs`: criterion-Benchmarks (`cargo bench -p bomscan-core`).
- `fuzz/`, `hfuzz/`, `afl/`: getrennte Fuzz-Workspaces für cargo-fuzz, honggfuzz
  und AFL++, alle über `parser::fuzz_drive`; `fuzz/` hat zusätzlich
  `fuzz_output_path` für `capfs::split_output_path`.

## crates/bomscan-cli/

Paket `bomscan`: das Binärprogramm `bomscan` und die Bibliothek `bomscan_cli`.

- `src/main.rs`, `src/cli.rs`, `src/init.rs`, `src/lib.rs`:
  [cli](entities/cli.md).
- `src/updater.rs`: [self-update](entities/self-update.md).
- `tests/`: End-to-End-Tests des Binärprogramms (`capfs_cli.rs`,
  `offline_db_cli.rs`, `update_cli.rs`, `updater_transport.rs`,
  `self_update_is_mandatory.rs`) und die ignorierten Live-Tests
  (`known_answer_live.rs`, `updater_live.rs`).
- `fuzz/`: cargo-fuzz-Workspace (`fuzz_cli_parse`, `fuzz_sha256sums`,
  `fuzz_versions`).

## crates/bomscan-server/

Nicht veröffentlichter API-Server: [server](entities/server.md).

- `src/main.rs`: Start, Bind-Adresse, Datenbankdatei.
- `src/db.rs`: Schema und Funktionen für API-Schlüssel.
- `src/routes/` (`mod.rs`, `auth.rs`, `scans.rs`): Routen und Handler.
- `src/errors.rs`: `ApiError` und seine HTTP-Zuordnung.

## .github/workflows/

- `ci.yml`: Formatierung, Clippy, Tests, ELF-Härtung, Shell-Skripte, Bruno,
  Playwright.
- `deep-testing.yml`: Fuzzing, Kani, Miri, langer Proptest-Lauf, cargo-mutants.
- `release.yml`: Release-Builds je Ziel.

Siehe [testing-strategy](concepts/testing-strategy.md).

## .cargo/

- `config.toml`: ELF-Härtungsoptionen je Linux-Ziel (PIE, Full RELRO, NX).
- `mutants.toml`: Konfiguration von cargo-mutants.

## .githooks/

`pre-commit` und `hooks.env`: das versionierte Pre-Commit-Gate.

## test/

- `bruno/`: Bruno-API-Sammlung für `bomscan-server` (`health`, `auth`, `scans`)
  und `run.sh`.
- `playwright/`: Browsertests der HTML- und CRA-Berichte und `run.sh`.
- `fixtures/`: `vuln-db.sql` und `xss-probe.cdx.json`.

## examples/

Zwei Beispiel-SBOMs einer fiktiven Gateway-Firmware:
`smart-gateway-firmware.cdx.json` und `smart-gateway-firmware.spdx.json`.

## release/

Release-Skripte (`build_release_targets.sh`, `verify_release_artifacts.sh`,
`create_release_on_gitlab.sh`, `create_release_on_crates.io.sh`,
`release_pipeline.sh`), jedes mit einem `.bats`-Test und einer README, dazu
veröffentlichte Binärprogramme und Prüfsummendateien.

## scripts/

`verify_elf_hardening.sh` mit seinem `.bats`-Test.

## csaf/

CSAF-Sicherheitshinweise, ein Verzeichnis je Hinweis unter `csaf/2026/`
(`bomscan-sa-2026-NNN.json` mit Prüfsummendateien).

## documentation/

Dokumente für Menschen; das Wiki verlinkt auf sie und wiederholt sie nicht.

- `User_Guide.md`, `Administrator_Guide.md`, `Developer_Guide.md`,
  `Troubleshooting_Guide.md`, `Test_Sequences.md`, jeweils in fünf Sprachen.
- `arc42/`: Architekturdokumentation (`en/01-...` bis `en/12-...`).
- `owasp-asvs/`, `threat-model/`, `asd-ste100/` und die Betriebshandbücher.
- `wiki/`: dieses Wiki.

## Dateien im Wurzelverzeichnis

`README.md` (mit `LIESMICH.md`, `LISEZMOI.md`, `LEEME.md`, `LEGGIMI.md`),
`QUICKSTART.md` und seine Übersetzungen, `REFERENCE.md`, `CONTRIBUTING.md`,
`CHANGELOG.md`, `SECURITY.md`, `structure.md`, `deny.toml`, `typos.toml`,
`.mdformat.toml`, `.rumdl.toml`, `.markdownlint.yaml`.
