# 9. Architectural decisions

The repository has no separate decision log. The decisions below are
reconstructed from the code, the manifests, code comments and the commit
history. Each record states the evidence. Where the code gives no reason, the
record says so and does not invent one.

## ADR-01: Split into a library and two binaries

- **Status:** In effect since the initial commit; crate names swapped in version
  0.2.0 (commit "Swap crate names: bomscan=CLI, bomscan-core=lib").
- **Decision:** All analysis logic is in `bomscan-core`. The CLI (`bomscan`) and
  the server (`bomscan-server`) are thin binaries on top.
- **Evidence:** `[workspace] members` in `Cargo.toml`; the server imports
  `bomscan_core::models::AnalysisReport` to accept uploads.
- **Consequence:** The server deserializes exactly the report type that the CLI
  serializes. A change to `AnalysisReport` affects the upload API.

## ADR-02: SQLite for local and server storage

- **Status:** In effect.
- **Decision:** Use SQLite through `rusqlite` with the `bundled` feature, both
  for the CLI database `~/.bomscan/vuln.db` and the server database
  `bomscan-server.db`.
- **Evidence:** `rusqlite = { version = "0.44", features = ["bundled"] }` in
  `Cargo.toml`; `db/mod.rs` in the core; `db.rs` in the server.
- **Consequence:** One file per installation, no database server. The bundled C
  code is the reason for the hardening in ADR-07. The server serializes all
  database access through one `Mutex<Connection>`.

## ADR-03: axum for the HTTP API

- **Status:** In effect.
- **Decision:** Build the server with `axum` 0.8 on `tokio`. Authentication is
  an `axum` middleware (`middleware::from_fn_with_state`) on the protected
  router.
- **Evidence:** `crates/bomscan-server/src/routes/mod.rs`.
- **Consequence:** Public and protected routes are separate routers that are
  merged. Errors implement `IntoResponse` (`errors.rs`).

## ADR-04: Online scan by default, offline scan as an option

- **Status:** In effect.
- **Decision:** `scan` queries OSV.dev, NVD and CISA KEV live. `--offline` uses
  only the local database. `db export` and `db import` carry the database to
  air-gapped hosts.
- **Evidence:** `ScanArgs::offline` in `cli.rs`; `vuln::match_offline`;
  `DbCommands::Export` and `DbCommands::Import`. A code comment states "online
  mode uses live APIs".
- **Consequence:** Offline results depend on the age and coverage of the local
  database. The CLI enforces a 30-day staleness limit and prints that an offline
  result is not a complete scan.

## ADR-05: Route by PURL type; never report a failed lookup as clean

- **Status:** In effect since the fix "stop reporting failed or impossible
  lookups as 'no vulnerabilities'" (2026-11-16).
- **Decision:** Only PURL types and distribution namespaces confirmed against
  the live OSV.dev API go to OSV.dev. All others go to NVD. Every failed or
  impossible lookup is a `ScanGap`, and gaps force exit code 2.
- **Evidence:** `OSV_PURL_TYPES`, `OSV_DISTRO_NAMESPACES`, `route` and
  `MatchOutcome::gaps` in `vuln/mod.rs`; `AnalysisReport::exit_code`.
- **Consequence:** A missing type costs a slower NVD query; a wrongly listed
  type would produce false clean results. The code comment prefers the first.

## ADR-06: rustls with *ring* and bundled root certificates

- **Status:** In effect.
- **Decision:** All HTTP clients use rustls with the *ring* provider and the
  Mozilla roots from `webpki-root-certs`. The OS trust store is not used.
- **Evidence:** `crates/bomscan-core/src/http.rs`. The comment states that
  *ring* is kept to avoid the aws-lc C build in the static musl release, and
  that a static binary then behaves the same on every host.
- **Consequence:** No post-quantum key exchange (X25519MLKEM768 needs
  aws-lc-rs). Corporate TLS-intercepting proxies with private CAs are not
  trusted.

## ADR-07: mimalloc in secure mode and hardened release binaries

- **Status:** In effect since commit "build: harden release binaries"
  (2026-12-14).
- **Decision:** Both binaries use `mimalloc` with the `secure` feature as the
  global allocator. Linux builds use PIE, Full RELRO and a non-executable stack,
  and C code gets `-fstack-protector-strong`. The release profile uses fat LTO,
  `panic = "abort"` and overflow checks.
- **Evidence:** `#[global_allocator]` in both `main.rs` files; `Cargo.toml`;
  `.cargo/config.toml`; `scripts/verify_elf_hardening.sh` in `ci.yml` and
  `release.yml`. The code comment names the reason: heap corruption in a C
  dependency (bundled SQLite) becomes harder to exploit.
- **Consequence:** The allocator is not target-gated, so all platforms use it.

## ADR-08: API keys stored as SHA-256 hashes

- **Status:** In effect.
- **Decision:** The server generates `sk_live_` keys from a CSPRNG and stores
  only the SHA-256 hash and a short prefix.
- **Evidence:** `generate_api_key`, `hash_key` and `verify_api_key` in
  `crates/bomscan-server/src/db.rs`.
- **Consequence:** A database leak does not reveal usable keys. A lost key
  cannot be recovered. The schema has `revoked_at`, but no endpoint sets it.

## ADR-09: Reject XML DTDs instead of configuring the parser

- **Status:** In effect since version 0.1.2 (commit "Add XXE protection").
- **Decision:** CycloneDX XML that contains `<!DOCTYPE` or `<!ENTITY` is
  rejected before parsing.
- **Evidence:** `parser/cyclonedx.rs`, with tests for both declarations.
- **Consequence:** Valid SBOMs with a DOCTYPE are refused. This is accepted as
  defense in depth.

## ADR-10: Capability-based file writes with cap-std

- **Status:** In effect since 0.3.8.
- **Decision:** Every file bomscan writes goes through a `cap_std::fs::Dir`
  (`cap-std` 4.0.3). `bomscan_core::capfs::open_ambient_dir` is the only call of
  `cap_std::ambient_authority`; it opens the current directory for `init`, the
  parent of the path given to `--badge` or `db export`, and `~/.bomscan` for the
  cache. All writers take a `&Dir`.
- **Evidence:** `crates/bomscan-core/src/capfs.rs`, its callers in `init.rs`,
  `report/badge.rs` and `db/mod.rs`; the escape tests in `capfs.rs` and
  `crates/bomscan-cli/tests/capfs_cli.rs`; the fuzz target `fuzz_output_path`.
- **Consequence:** A `..` path or a symlink that points out of the target
  directory is refused instead of followed. `init` without `--force` creates
  files with `create_new`, so there is no window between the existence check and
  the write. `db import` writes a temporary file in `~/.bomscan` and renames it
  over `vuln.db`. An existing `~/.bomscan` that is a symlink is still followed,
  because it is opened at the trust boundary. SQLite still opens `vuln.db` by
  path, because `rusqlite` cannot take a `Dir`; reading the SBOM is an ambient
  read of the path the user gave, done with one open so the size check and the
  read see the same file.
- **Enforcement:** `cap-tempfile` stays on the same version as `cap-std`.
  `crates/bomscan-core/tests/capfs_boundary.rs` fails on a `std::fs` use without
  an `// allow-std-fs: <reason>` comment, on an ambient write and on
  `ambient_authority` outside `capfs.rs`. `tests/test_path_security.rs` runs the
  57 path-traversal vectors of skills/rust-path-security against the writer. A
  `cargo capsec audit` before and after the change shows no ambient filesystem
  write left in product code.

## References

Method:

- [arc42 overview](https://arc42.org/overview)
- [arc42 documentation: section 9, architecture decisions](https://docs.arc42.org/section-9/)
- [Architectural Decision Records (ADR)](https://adr.github.io/)
- [MADR: Markdown Architectural Decision Records](https://adr.github.io/madr/)

Specifications and guidance:

- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)
- [OWASP XML External Entity Prevention Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/XML_External_Entity_Prevention_Cheat_Sheet.html)
- [NIST FIPS 180-4: the SHA-256 hash function](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)

Libraries and tools:

- [cap-std](https://docs.rs/cap-std/latest/cap_std/)
- [cap-tempfile](https://docs.rs/cap-tempfile/latest/cap_tempfile/)
- [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/)
- [axum: the HTTP framework of the server](https://docs.rs/axum/latest/axum/)
- [tokio](https://docs.rs/tokio/latest/tokio/)
- [rustls](https://docs.rs/rustls/latest/rustls/)
- [ring](https://docs.rs/ring/latest/ring/)
- [aws-lc-rs](https://docs.rs/aws-lc-rs/latest/aws_lc_rs/)
- [webpki-root-certs](https://docs.rs/webpki-root-certs/latest/webpki_root_certs/)
- [mimalloc: the allocator and its secure mode](https://github.com/microsoft/mimalloc)
- [rustc code generation options: `relro-level` and `relocation-model`](https://doc.rust-lang.org/rustc/codegen-options/index.html)
- [The Cargo book: release profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)

Related documents in this repository:

- [CHANGELOG](../../../CHANGELOG.md)
- [Workspace manifest `Cargo.toml`](../../../Cargo.toml)
- [`.cargo/config.toml`](../../../.cargo/config.toml)
- [`crates/bomscan-core/src/vuln/mod.rs`](../../../crates/bomscan-core/src/vuln/mod.rs)
- [`crates/bomscan-core/src/http.rs`](../../../crates/bomscan-core/src/http.rs)
- [`crates/bomscan-core/src/parser/cyclonedx.rs`](../../../crates/bomscan-core/src/parser/cyclonedx.rs)
- [`crates/bomscan-core/src/db/mod.rs`](../../../crates/bomscan-core/src/db/mod.rs)
- [`crates/bomscan-cli/src/cli.rs`](../../../crates/bomscan-cli/src/cli.rs)
- [`crates/bomscan-server/src/routes/mod.rs`](../../../crates/bomscan-server/src/routes/mod.rs)
- [`crates/bomscan-server/src/db.rs`](../../../crates/bomscan-server/src/db.rs)
- [`crates/bomscan-server/src/errors.rs`](../../../crates/bomscan-server/src/errors.rs)
- [`scripts/verify_elf_hardening.sh`](../../../scripts/verify_elf_hardening.sh)
