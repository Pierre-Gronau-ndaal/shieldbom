# Mapa del código

> Última reconstrucción completa: 2026-12-19 @ 07aacbb

Mapa del repositorio, directorio por directorio. Un elemento de la lista enlaza
con una página de la wiki cuando existe. La descripción de la estructura
destinada a personas es [structure.md](../../../structure.md).

## Workspace de Cargo (`Cargo.toml`)

Tres miembros: `crates/bomscan-core`, `crates/bomscan-cli`,
`crates/bomscan-server`. Las versiones compartidas y el perfil de publicación
(`lto = "fat"`, `panic = "abort"`, `overflow-checks = true`), así como el perfil
`mutants`, están en el `Cargo.toml` del workspace. `Cargo.lock` está incluido en
el repositorio.

## crates/bomscan-core/

Crate de biblioteca `bomscan-core`: todo excepto la línea de comandos.

- `src/lib.rs`: lista de módulos.
- `src/models.rs`, `src/errors.rs`: [data-model](entities/data-model.md).
- `src/parser/` (`mod.rs`, `spdx.rs`, `cyclonedx.rs`):
  [parser](entities/parser.md).
- `src/license/mod.rs`: comprobación de licencias, véase
  [parser](entities/parser.md).
- `src/vuln/mod.rs`, `src/vuln/kev.rs`: [vuln-router](entities/vuln-router.md).
- `src/vuln/osv.rs`: [osv-client](entities/osv-client.md).
- `src/vuln/nvd.rs`: [nvd-client](entities/nvd-client.md).
- `src/db/mod.rs`: [local-database](entities/local-database.md).
- `src/report/` (`mod.rs`, `sarif.rs`, `html.rs`, `cra.rs`, `badge.rs`, dos
  plantillas Tera): [report](entities/report.md).
- `src/version.rs`: [version](entities/version.md).
- `src/capfs.rs`: [capfs](entities/capfs.md).
- `src/http.rs`: [http-tls](entities/http-tls.md).
- `tests/`: pruebas de integración y de propiedades (`capfs_boundary.rs`,
  `db_home.rs`, `proptest_license.rs`, `proptest_parser.rs`,
  `proptest_version.rs`, `test_path_security.rs`); véase
  [testing-strategy](concepts/testing-strategy.md).
- `benches/sbom.rs`: benchmarks de criterion (`cargo bench -p bomscan-core`).
- `fuzz/`, `hfuzz/`, `afl/`: workspaces de fuzzing separados para cargo-fuzz,
  honggfuzz y AFL++, todos sobre `parser::fuzz_drive`; `fuzz/` incluye además
  `fuzz_output_path` para `capfs::split_output_path`.

## crates/bomscan-cli/

Paquete `bomscan`: el binario `bomscan` y la biblioteca `bomscan_cli`.

- `src/main.rs`, `src/cli.rs`, `src/init.rs`, `src/lib.rs`:
  [cli](entities/cli.md).
- `src/updater.rs`: [self-update](entities/self-update.md).
- `tests/`: pruebas de extremo a extremo del binario (`capfs_cli.rs`,
  `offline_db_cli.rs`, `update_cli.rs`, `updater_transport.rs`,
  `self_update_is_mandatory.rs`) y las pruebas en vivo ignoradas
  (`known_answer_live.rs`, `updater_live.rs`).
- `fuzz/`: workspace de cargo-fuzz (`fuzz_cli_parse`, `fuzz_sha256sums`,
  `fuzz_versions`).

## crates/bomscan-server/

Servidor de API no publicado: [server](entities/server.md).

- `src/main.rs`: arranque, dirección de escucha, archivo de base de datos.
- `src/db.rs`: esquema y funciones de claves de API.
- `src/routes/` (`mod.rs`, `auth.rs`, `scans.rs`): rutas y manejadores.
- `src/errors.rs`: `ApiError` y su correspondencia con HTTP.

## .github/workflows/

- `ci.yml`: formato, Clippy, pruebas, endurecimiento ELF, scripts de shell,
  Bruno, Playwright.
- `deep-testing.yml`: fuzzing, Kani, Miri, proptest largo, cargo-mutants.
- `release.yml`: compilaciones de publicación por destino.

Véase [testing-strategy](concepts/testing-strategy.md).

## .cargo/

- `config.toml`: opciones de endurecimiento ELF por destino Linux (PIE, Full
  RELRO, NX).
- `mutants.toml`: configuración de cargo-mutants.

## .githooks/

`pre-commit` y `hooks.env`: la barrera de pre-commit versionada.

## test/

- `bruno/`: colección de API de Bruno para `bomscan-server` (`health`, `auth`,
  `scans`) y `run.sh`.
- `playwright/`: pruebas en navegador de los informes HTML y CRA, y `run.sh`.
- `fixtures/`: `vuln-db.sql` y `xss-probe.cdx.json`.

## examples/

Dos SBOM de ejemplo de un firmware de pasarela ficticio:
`smart-gateway-firmware.cdx.json` y `smart-gateway-firmware.spdx.json`.

## release/

Scripts de publicación (`build_release_targets.sh`,
`verify_release_artifacts.sh`, `create_release_on_gitlab.sh`,
`create_release_on_crates.io.sh`, `release_pipeline.sh`), cada uno con una
prueba `.bats` y un README, además de los binarios publicados y los archivos de
sumas de comprobación.

## scripts/

`verify_elf_hardening.sh` con su prueba `.bats`.

## csaf/

Avisos de seguridad CSAF, un directorio por aviso bajo `csaf/2026/`
(`bomscan-sa-2026-NNN.json` con archivos de sumas de comprobación).

## documentation/

Documentos destinados a personas; la wiki enlaza con ellos y no los repite.

- `User_Guide.md`, `Administrator_Guide.md`, `Developer_Guide.md`,
  `Troubleshooting_Guide.md`, `Test_Sequences.md`, cada uno en cinco idiomas.
- `arc42/`: documentación de arquitectura (`en/01-...` a `en/12-...`).
- `owasp-asvs/`, `threat-model/`, `asd-ste100/` y las guías de operación.
- `wiki/`: esta wiki.

## Archivos de la raíz

`README.md` (con `LIESMICH.md`, `LISEZMOI.md`, `LEEME.md`, `LEGGIMI.md`),
`QUICKSTART.md` y sus traducciones, `REFERENCE.md`, `CONTRIBUTING.md`,
`CHANGELOG.md`, `SECURITY.md`, `structure.md`, `deny.toml`, `typos.toml`,
`.mdformat.toml`, `.rumdl.toml`, `.markdownlint.yaml`.
