# 5. Building block view

## Level 1: crates

The Cargo workspace has three members. Both binaries depend on the library; the
binaries do not depend on each other.

![Building blocks (Mermaid)](../diagrams/building-blocks-mermaid.svg)

The PlantUML rendering of the same view is
[building-blocks-plantuml.svg](../diagrams/building-blocks-plantuml.svg).

| Crate              | Kind                                        | Responsibility                                                                         |
| ------------------ | ------------------------------------------- | -------------------------------------------------------------------------------------- |
| `shieldbom-core`   | Library                                     | SBOM parsing, vulnerability matching, local database, license check, report rendering. |
| `shieldbom`        | Binary `shieldbom` (`crates/shieldbom-cli`) | Command-line interface, command dispatch, scan upload, project initialization.         |
| `shieldbom-server` | Binary `shieldbom-server`, not published    | HTTP API that registers accounts and stores uploaded scans.                            |

## Level 2: `shieldbom-core`

| Module    | Responsibility                                                                                                                                                   |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `parser`  | `parse_sbom` checks the file size, detects the format and calls `spdx` or `cyclonedx`. Enforces the component limit. Hosts the shared `fuzz_drive` entry points. |
| `models`  | Domain types: `Component`, `ParsedSbom`, `VulnMatch`, `Severity`, `LicenseIssue`, `ScanGap`, `AnalysisReport`, `AnalysisStats`. Computes the exit code.          |
| `vuln`    | Routes components to `osv`, `nvd` or both, merges duplicates, enriches with `kev`. Tracks unreachable hosts and records gaps. `match_offline` delegates to `db`. |
| `db`      | Local SQLite database `~/.shieldbom/vuln.db`: `update`, `info`, `export`, `import`, `staleness_days`, `lookup_offline`.                                          |
| `license` | Flags missing licenses, a fixed list of copyleft licenses, and identifiers that are not in its built-in list of known licenses.                                  |
| `report`  | Renders table, JSON, SARIF 2.1.0, HTML and CRA output. Writes the SVG badge. Strips ANSI sequences and control characters from SBOM text.                        |
| `version` | Version parsing and range checks used for NVD applicability, CPE parsing and vendor matching.                                                                    |
| `http`    | `client_builder`: the shared `reqwest` client policy with the *ring* provider and the bundled Mozilla roots.                                                     |
| `errors`  | `ShieldBomError`, the typed error set of the library.                                                                                                            |

## Level 2: `shieldbom` (CLI)

| File      | Responsibility                                                                                                         |
| --------- | ---------------------------------------------------------------------------------------------------------------------- |
| `cli.rs`  | `clap` definitions for `scan`, `validate`, `db`, `init` and `version`, the severity filter and CRA product flags.      |
| `main.rs` | Installs mimalloc and `tracing`, dispatches the commands, prints warnings and gaps, uploads results (`--sync`).        |
| `init.rs` | Writes `.github/workflows/shieldbom.yml` or `gitlab-shieldbom.yml`, and always `shieldbom.toml`. `--force` overwrites. |

## Level 2: `shieldbom-server`

| File              | Responsibility                                                                                             |
| ----------------- | ---------------------------------------------------------------------------------------------------------- |
| `main.rs`         | Opens `shieldbom-server.db`, creates the schema, binds `0.0.0.0:3000`, serves the router.                  |
| `routes/mod.rs`   | Router: public `/health` and `POST /api/v1/auth/register`; protected scan routes behind `require_api_key`. |
| `routes/auth.rs`  | Registration: validates the email, creates the account and one API key.                                    |
| `routes/scans.rs` | `POST /api/v1/scans`, `GET /api/v1/scans` (paged, limit 1 to 100, default 20), `GET /api/v1/scans/{id}`.   |
| `db.rs`           | Schema for `accounts`, `api_keys`, `scans`; key generation, SHA-256 hashing and lookup.                    |
| `errors.rs`       | `ApiError` maps to HTTP 400, 401, 404 or 500 with a JSON body `{"error": "..."}`.                          |

The server shares one `rusqlite::Connection` through `Arc<Mutex<_>>` in
`AppState`.

## References

Method:

- [arc42 overview](https://arc42.org/overview)
- [arc42 documentation: section 5, building block view](https://docs.arc42.org/section-5/)

Specifications:

- [OASIS SARIF 2.1.0 specification](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)
- [NISTIR 7695: CPE 2.3 naming specification](https://csrc.nist.gov/pubs/ir/7695/final)

Libraries and tools:

- [Mermaid documentation](https://mermaid.js.org/)
- [PlantUML](https://plantuml.com/)
- [clap](https://docs.rs/clap/latest/clap/)
- [reqwest](https://docs.rs/reqwest/latest/reqwest/)
- [axum: the HTTP framework of the server](https://docs.rs/axum/latest/axum/)
- [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/)
- [mimalloc: the allocator and its secure mode](https://github.com/microsoft/mimalloc)
- [tracing](https://docs.rs/tracing/latest/tracing/)

Related documents in this repository:

- [ShieldBOM reference: commands, options and HTTP API](../../../REFERENCE.md)
- [Developer guide](../../Developer_Guide.md)
- [Building blocks diagram (Mermaid source)](../diagrams/building-blocks-mermaid.mmd)
- [Building blocks diagram (PlantUML source)](../diagrams/building-blocks-plantuml.puml)
- [`crates/shieldbom-core/src/`](../../../crates/shieldbom-core/src/)
- [`crates/shieldbom-cli/src/cli.rs`](../../../crates/shieldbom-cli/src/cli.rs)
- [`crates/shieldbom-cli/src/main.rs`](../../../crates/shieldbom-cli/src/main.rs)
- [`crates/shieldbom-cli/src/init.rs`](../../../crates/shieldbom-cli/src/init.rs)
- [`crates/shieldbom-server/src/main.rs`](../../../crates/shieldbom-server/src/main.rs)
- [`crates/shieldbom-server/src/routes/`](../../../crates/shieldbom-server/src/routes/)
- [`crates/shieldbom-server/src/db.rs`](../../../crates/shieldbom-server/src/db.rs)
- [`crates/shieldbom-server/src/errors.rs`](../../../crates/shieldbom-server/src/errors.rs)
