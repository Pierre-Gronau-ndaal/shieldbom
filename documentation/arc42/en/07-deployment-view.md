# 7. Deployment view

![Deployment (Mermaid)](../diagrams/deployment-mermaid.svg)

The PlantUML rendering of the same view is
[deployment-plantuml.svg](../diagrams/deployment-plantuml.svg).

## Infrastructure level 1

| Node                     | Deployed artifact       | Persistent state                                             |
| ------------------------ | ----------------------- | ------------------------------------------------------------ |
| Workstation or CI runner | `bomscan` binary        | `~/.bomscan/vuln.db` (only after `db update` or `db import`) |
| Air-gapped host          | `bomscan` binary        | `~/.bomscan/vuln.db`, imported from a file                   |
| Server host              | `bomscan-server` binary | `bomscan-server.db` in the working directory                 |

## Build and release

The canonical releases are the GitLab releases of
`gitlab.com/vPierre/ndaal_public_bomscan`. The tooling in `release/` builds the
CLI for six targets and publishes these artifacts:

| Channel        | Artifact                                                                              |
| -------------- | ------------------------------------------------------------------------------------- |
| crates.io      | The crates `bomscan-core` and `bomscan`. `cargo install bomscan` builds from source.  |
| GitLab release | Raw binaries `bomscan-<version>-<target>`, `.exe` on Windows.                         |
| GitLab release | Five checksum sidecars for each binary: SHA-256, SHA-512, SHA3-512, BLAKE3, SHAKE256. |
| GitLab release | `bomscan-<version>-SHA256SUMS.txt`, the SHA-256 list of all binaries of the release.  |
| Repository     | `release/SHA256SUMS`, the cumulative SHA-256 list of all releases.                    |

The targets are `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`,
`x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-gnu` and
`aarch64-pc-windows-gnullvm`. `[package.metadata.binstall]` in
`crates/bomscan-cli/Cargo.toml` lets `cargo binstall bomscan` download the
binary for the host target from the GitLab release. The release tooling is
described in [release/README.md](../../../release/README.md).

The GitHub repository is a mirror. Its workflow `.github/workflows/release.yml`
builds the CLI for four targets when a `v*` tag is pushed and attaches archives
without checksums to a GitHub release:

| Target                       | Runner           | Build tool | Archive  |
| ---------------------------- | ---------------- | ---------- | -------- |
| `x86_64-unknown-linux-gnu`   | `ubuntu-latest`  | `cargo`    | `tar.gz` |
| `aarch64-unknown-linux-musl` | `ubuntu-latest`  | `cross`    | `tar.gz` |
| `aarch64-apple-darwin`       | `macos-latest`   | `cargo`    | `tar.gz` |
| `x86_64-pc-windows-msvc`     | `windows-latest` | `cargo`    | `zip`    |

For every Linux target, the GitHub release job runs
`scripts/verify_elf_hardening.sh` on the built `bomscan` binary. The job fails
if PIE, Full RELRO or the non-executable stack is missing. The CI workflow runs
the same check on each push to `master` and on each pull request: for the CLI
and the server on `x86_64-unknown-linux-gnu`, and for the CLI on
`aarch64-unknown-linux-musl`.

The releases contain only the CLI. The server is built from source
(`cargo build --release -p bomscan-server`).

## Server operation

- The server binds `0.0.0.0:3000`. The address is fixed in `main.rs`; there is
  no flag or environment variable to change it.
- The server speaks plain HTTP. TLS termination needs a reverse proxy in front
  of it.
- The database file `bomscan-server.db` is created in the current working
  directory at start. The schema is created with `CREATE TABLE IF NOT EXISTS`.
- `GET /health` returns `ok` and needs no authentication.
- `RUST_LOG` controls the log level.

## CLI operation

- Online scans need outbound HTTPS to `api.osv.dev`, `services.nvd.nist.gov` and
  `www.cisa.gov`. Connect timeouts are 10 s; request timeouts are 30 s for
  OSV.dev and KEV and 60 s for NVD.
- `BOMSCAN_NVD_API_KEY` reduces the delay between NVD requests from 6.5 s to
  0.65 s.
- Offline scans need a database in `~/.bomscan/vuln.db`. The CLI warns at 7 days
  of age and refuses at 30 days without `--allow-stale`.

## References

Method:

- [arc42 overview](https://arc42.org/overview)
- [arc42 documentation: section 7, deployment view](https://docs.arc42.org/section-7/)

Services:

- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [NVD API key request](https://nvd.nist.gov/developers/request-an-api-key)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)

Libraries and tools:

- [Mermaid documentation](https://mermaid.js.org/)
- [PlantUML](https://plantuml.com/)
- [The Cargo book: `cargo build` and `cargo install`](https://doc.rust-lang.org/cargo/)
- [cross: zero-setup cross compilation](https://github.com/cross-rs/cross)
- [cargo-binstall](https://github.com/cargo-bins/cargo-binstall)
- [GitLab: releases](https://docs.gitlab.com/user/project/releases/)
- [GitHub Actions documentation](https://docs.github.com/en/actions)
- [rustc code generation options: `relro-level` and `relocation-model`](https://doc.rust-lang.org/rustc/codegen-options/index.html)
- [GNU binutils: `readelf`](https://sourceware.org/binutils/docs/binutils/readelf.html)
- [SQLite documentation](https://sqlite.org/docs.html)
- [tracing-subscriber `EnvFilter` (`RUST_LOG` syntax)](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)

Related documents in this repository:

- [Administrator guide](../../Administrator_Guide.md)
- [Troubleshooting guide](../../Troubleshooting_Guide.md)
- [Deployment diagram (Mermaid source)](../diagrams/deployment-mermaid.mmd)
- [Deployment diagram (PlantUML source)](../diagrams/deployment-plantuml.puml)
- [Release tooling README](../../../release/README.md)
- [Release workflow `release.yml`](../../../.github/workflows/release.yml)
- [CI workflow `ci.yml`](../../../.github/workflows/ci.yml)
- [`scripts/verify_elf_hardening.sh`](../../../scripts/verify_elf_hardening.sh)
- [ELF hardening check README](../../../scripts/verify_elf_hardening.README.md)
- [`crates/bomscan-server/src/main.rs`](../../../crates/bomscan-server/src/main.rs)
