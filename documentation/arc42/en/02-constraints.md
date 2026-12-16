# 2. Constraints

## Technical constraints

| Constraint                    | Source in the repository                                                                                                                                                                                                                                                                                                                                         |
| ----------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Rust, edition 2021            | `[workspace.package]` in `Cargo.toml`. CI uses the stable toolchain; the deep-testing jobs use nightly.                                                                                                                                                                                                                                                          |
| Cargo workspace with 3 crates | `crates/bomscan-core`, `crates/bomscan-cli` (package `bomscan`), `crates/bomscan-server`.                                                                                                                                                                                                                                                                        |
| SBOM standards                | SPDX 2.3 (JSON, tag-value) and CycloneDX 1.4 to 1.7 (JSON, XML), see `SourceFormat` in `models.rs`.                                                                                                                                                                                                                                                              |
| External data sources         | OSV.dev query API, NVD CVE API 2.0, CISA KEV JSON feed. Their URLs are constants in `crates/bomscan-core/src/vuln/`.                                                                                                                                                                                                                                             |
| NVD rate limit                | The client waits 6.5 s between requests without an API key and 0.65 s with `BOMSCAN_NVD_API_KEY` (`vuln/nvd.rs`).                                                                                                                                                                                                                                                |
| TLS                           | rustls with the *ring* provider and the bundled Mozilla roots (`webpki-root-certs`). The OS trust store is not used.                                                                                                                                                                                                                                             |
| Storage                       | SQLite through `rusqlite` with the `bundled` feature, for the CLI cache and for the server.                                                                                                                                                                                                                                                                      |
| Input limits                  | SBOM file at most 50 MB, at most 100,000 components (`parser/mod.rs`).                                                                                                                                                                                                                                                                                           |
| Release targets               | GitLab release: `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, `x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-gnu`, `aarch64-pc-windows-gnullvm` (`release/build_release_targets.sh`). GitHub mirror: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-musl`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc` (`release.yml`). |
| Linux binary hardening        | PIE, Full RELRO and a non-executable stack, set in `.cargo/config.toml` and verified by `scripts/verify_elf_hardening.sh`.                                                                                                                                                                                                                                       |
| Release profile               | `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`, `overflow-checks = true`.                                                                                                                                                                                                                                                            |

## Organizational constraints

| Constraint               | Description                                                                                                                                                                                                                                               |
| ------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| License                  | Apache License 2.0 for the whole workspace (`LICENSE`, `license` in `Cargo.toml`).                                                                                                                                                                        |
| Fork relationship        | This repository is a fork of `kazu11max17/shieldbom`, renamed to bomscan. The primary repository is `gitlab.com/vPierre/ndaal_public_bomscan`; `github.com/Pierre-Gronau-ndaal/shieldbom` is a mirror. The package metadata points to GitLab.             |
| Publishing               | `bomscan-core` and `bomscan` are published on crates.io; `bomscan-server` has `publish = false`. Each GitLab release has raw binaries with five checksum sidecars and a `SHA256SUMS` list; `[package.metadata.binstall]` points `cargo binstall` to them. |
| CI gates                 | `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --workspace`, ELF hardening, shell, Bruno, Playwright.                                                                                                                                    |
| Vulnerability advisories | Security advisories for dependency updates are kept as CSAF documents under `csaf/2026/`.                                                                                                                                                                 |

## Conventions

- Errors in the library use `thiserror` (`BomscanError`) and cross into `anyhow`
  at the call sites.
- Logging uses `tracing`. The filter comes from the `RUST_LOG` environment
  variable through `tracing_subscriber::EnvFilter::from_default_env`.
- Reports go to standard output. Progress messages, warnings and the disclaimer
  go to standard error, so that JSON and SARIF output stays machine-readable.

## References

Method:

- [arc42 overview](https://arc42.org/overview)
- [arc42 documentation: section 2, architecture constraints](https://docs.arc42.org/section-2/)

Specifications and services:

- [SPDX 2.3 specification](https://spdx.github.io/spdx-spec/v2.3/)
- [CycloneDX specification overview](https://cyclonedx.org/specification/overview/)
- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [NVD API key request](https://nvd.nist.gov/developers/request-an-api-key)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [OASIS CSAF 2.1 specification](https://docs.oasis-open.org/csaf/csaf/v2.1/)
- [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0)

Libraries and tools:

- [The Cargo book](https://doc.rust-lang.org/cargo/)
- [The Cargo book: release profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
- [rustc code generation options: `relro-level` and `relocation-model`](https://doc.rust-lang.org/rustc/codegen-options/index.html)
- [rustls](https://docs.rs/rustls/latest/rustls/)
- [ring](https://docs.rs/ring/latest/ring/)
- [webpki-root-certs](https://docs.rs/webpki-root-certs/latest/webpki_root_certs/)
- [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/)
- [thiserror](https://docs.rs/thiserror/latest/thiserror/)
- [anyhow](https://docs.rs/anyhow/latest/anyhow/)
- [tracing](https://docs.rs/tracing/latest/tracing/)
- [tracing-subscriber `EnvFilter` (`RUST_LOG` syntax)](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)

Related documents in this repository:

- [bomscan reference: commands, options and HTTP API](../../../REFERENCE.md)
- [Administrator guide](../../Administrator_Guide.md)
- [Developer guide](../../Developer_Guide.md)
- [Workspace manifest `Cargo.toml`](../../../Cargo.toml)
- [`.cargo/config.toml`](../../../.cargo/config.toml)
- [`crates/bomscan-core/src/models.rs`](../../../crates/bomscan-core/src/models.rs)
- [`crates/bomscan-core/src/parser/mod.rs`](../../../crates/bomscan-core/src/parser/mod.rs)
- [`crates/bomscan-core/src/vuln/nvd.rs`](../../../crates/bomscan-core/src/vuln/nvd.rs)
- [`scripts/verify_elf_hardening.sh`](../../../scripts/verify_elf_hardening.sh)
- [Release workflow `release.yml`](../../../.github/workflows/release.yml)
- [CSAF advisories](../../../csaf/2026/)
- [LICENSE](../../../LICENSE)
