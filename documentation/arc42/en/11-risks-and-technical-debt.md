# 11. Risks and technical debt

Each entry names the code that shows the risk. The priority is an assessment by
the authors of this document.

## Risks

| ID  | Risk                                                                                                                                                                                                                                                                              | Evidence                                                      | Priority |
| --- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------- | -------- |
| R1  | Exit code 1 has two meanings. Errors that reach `main` as `anyhow::Error` (for example `--sync` without a key, a failed upload, a missing offline database) end the process with status 1, which also means "findings above the threshold". The help text documents 2 for errors. | `main` returns `anyhow::Result<()>`; `after_help` in `cli.rs` | High     |
| R2  | The server speaks plain HTTP on a fixed address `0.0.0.0:3000`. API keys and reports travel unencrypted unless a reverse proxy terminates TLS.                                                                                                                                    | `crates/bomscan-server/src/main.rs`                           | High     |
| R3  | Registration is open: any client can create accounts and keys. There is no rate limit and no email verification.                                                                                                                                                                  | `routes/auth.rs`, `routes/mod.rs`                             | High     |
| R4  | The default `--server` is `https://api.shieldbom.com`, a host outside this repository. `--sync` without `--server` or `BOMSCAN_SERVER_URL` sends the complete report there.                                                                                                       | `ScanArgs::server` in `cli.rs`                                | Medium   |
| R5  | Offline coverage is narrow. `db update` fetches 16 seed packages; components outside them give no offline findings. Since 0.3.9 an incomplete update is reported (exit code 2) and does not move `last_updated`, so the 30-day check still applies.                               | `SEED_PACKAGES` and `update` in `db/mod.rs`                   | Medium   |
| R6  | A component without a PURL is matched offline by package name in every ecosystem, so npm and PyPI packages of the same name can match. Since 0.3.9 a component with a PURL matches only its own package (no `LIKE` prefix match).                                                 | `lookup_offline_with_path` in `db/mod.rs`                     | Low      |
| R7  | Scans with many NVD-routed components are slow: requests are sequential with a 6.5 s delay without an API key.                                                                                                                                                                    | `DELAY_WITHOUT_KEY` in `vuln/nvd.rs`                          | Medium   |
| R8  | The server holds one SQLite connection behind a `std::sync::Mutex` and calls `lock().unwrap()`. All requests are serialized, and a panic while the lock is held poisons it for every later request.                                                                               | `AppState` in `main.rs`; route handlers                       | Medium   |
| R9  | Online results depend on third-party services and their data quality (OSV.dev, NVD, CISA KEV). The tool reports gaps, but cannot detect wrong or missing upstream data.                                                                                                           | `vuln/`; disclaimer in `report/mod.rs`                        | Medium   |
| R10 | *ring* offers no post-quantum key exchange, and only the bundled Mozilla roots are trusted. Networks with TLS inspection and a private CA cannot be used.                                                                                                                         | `crates/bomscan-core/src/http.rs`                             | Low      |

## Technical debt

| ID  | Debt                                                                                                          | Evidence                                                    |
| --- | ------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------- |
| D1  | `scan --db PATH` is parsed but never read. Offline scans always use `~/.bomscan/vuln.db`.                     | `ScanArgs::db` in `cli.rs`; `commands::scan`                |
| D2  | API keys cannot be revoked or rotated through the API. The column `revoked_at` exists, but no code writes it. | `crates/bomscan-server/src/db.rs`                           |
| D3  | The server has no schema migration. `CREATE TABLE IF NOT EXISTS` does not change existing tables.             | `db::init` in the server                                    |
| D4  | The server address, port and database path are hard-coded.                                                    | `crates/bomscan-server/src/main.rs`                         |
| D5  | Resolved: the package metadata (`repository`, `homepage`) points to this fork since the rename to bomscan.    | `[workspace.package]` in `Cargo.toml`                       |
| D6  | Row errors in the offline lookup are dropped by `rows.flatten()`; a corrupt row disappears without a gap.     | `lookup_offline_with_path` in `db/mod.rs`                   |
| D7  | Copyleft and known-license lists are fixed in the code and need a release to change.                          | `COPYLEFT_LICENSES`, `is_known_license` in `license/mod.rs` |

## References

Method:

- [arc42 overview](https://arc42.org/overview)
- [arc42 documentation: section 11, risks and technical debt](https://docs.arc42.org/section-11/)

Services and libraries:

- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [NVD API key request](https://nvd.nist.gov/developers/request-an-api-key)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)
- [rustls](https://docs.rs/rustls/latest/rustls/)
- [ring](https://docs.rs/ring/latest/ring/)
- [Rust standard library: `std::sync::Mutex` and poisoning](https://doc.rust-lang.org/std/sync/struct.Mutex.html)
- [SQLite: the `LIKE` operator](https://sqlite.org/lang_expr.html#the_like_glob_regexp_match_and_extract_operators)

Related documents in this repository:

- [bomscan reference: commands, options and HTTP API](../../../REFERENCE.md)
- [Administrator guide](../../Administrator_Guide.md)
- [Troubleshooting guide](../../Troubleshooting_Guide.md)
- [SECURITY.md](../../../SECURITY.md)
- [`crates/bomscan-cli/src/cli.rs`](../../../crates/bomscan-cli/src/cli.rs)
- [`crates/bomscan-cli/src/main.rs`](../../../crates/bomscan-cli/src/main.rs)
- [`crates/bomscan-core/src/db/mod.rs`](../../../crates/bomscan-core/src/db/mod.rs)
- [`crates/bomscan-core/src/vuln/nvd.rs`](../../../crates/bomscan-core/src/vuln/nvd.rs)
- [`crates/bomscan-core/src/http.rs`](../../../crates/bomscan-core/src/http.rs)
- [`crates/bomscan-core/src/license/mod.rs`](../../../crates/bomscan-core/src/license/mod.rs)
- [`crates/bomscan-server/src/main.rs`](../../../crates/bomscan-server/src/main.rs)
- [`crates/bomscan-server/src/routes/auth.rs`](../../../crates/bomscan-server/src/routes/auth.rs)
- [`crates/bomscan-server/src/db.rs`](../../../crates/bomscan-server/src/db.rs)
- [Workspace manifest `Cargo.toml`](../../../Cargo.toml)
