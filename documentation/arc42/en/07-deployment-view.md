# 7. Deployment view

![Deployment (Mermaid)](../diagrams/deployment-mermaid.svg)

The PlantUML rendering of the same view is
[deployment-plantuml.svg](../diagrams/deployment-plantuml.svg).

## Infrastructure level 1

| Node                     | Deployed artifact         | Persistent state                                               |
| ------------------------ | ------------------------- | -------------------------------------------------------------- |
| Workstation or CI runner | `shieldbom` binary        | `~/.shieldbom/vuln.db` (only after `db update` or `db import`) |
| Air-gapped host          | `shieldbom` binary        | `~/.shieldbom/vuln.db`, imported from a file                   |
| Server host              | `shieldbom-server` binary | `shieldbom-server.db` in the working directory                 |

## Build and release

The workflow `.github/workflows/release.yml` builds the CLI for four targets and
attaches the archives to a GitHub release:

| Target                       | Runner           | Build tool | Archive  |
| ---------------------------- | ---------------- | ---------- | -------- |
| `x86_64-unknown-linux-gnu`   | `ubuntu-latest`  | `cargo`    | `tar.gz` |
| `aarch64-unknown-linux-musl` | `ubuntu-latest`  | `cross`    | `tar.gz` |
| `aarch64-apple-darwin`       | `macos-latest`   | `cargo`    | `tar.gz` |
| `x86_64-pc-windows-msvc`     | `windows-latest` | `cargo`    | `zip`    |

For every Linux target, the release job runs `scripts/verify_elf_hardening.sh`
on the built `shieldbom` binary. The job fails if PIE, Full RELRO or the
non-executable stack is missing. The CI workflow runs the same check on each
push to `master` and on each pull request: for the CLI and the server on
`x86_64-unknown-linux-gnu`, and for the CLI on `aarch64-unknown-linux-musl`.

The release archives contain only the CLI. The server is built from source
(`cargo build --release -p shieldbom-server`).

## Server operation

- The server binds `0.0.0.0:3000`. The address is fixed in `main.rs`; there is
  no flag or environment variable to change it.
- The server speaks plain HTTP. TLS termination needs a reverse proxy in front
  of it.
- The database file `shieldbom-server.db` is created in the current working
  directory at start. The schema is created with `CREATE TABLE IF NOT EXISTS`.
- `GET /health` returns `ok` and needs no authentication.
- `RUST_LOG` controls the log level.

## CLI operation

- Online scans need outbound HTTPS to `api.osv.dev`, `services.nvd.nist.gov` and
  `www.cisa.gov`. Connect timeouts are 10 s; request timeouts are 30 s for
  OSV.dev and KEV and 60 s for NVD.
- `SHIELDBOM_NVD_API_KEY` reduces the delay between NVD requests from 6.5 s to
  0.65 s.
- Offline scans need a database in `~/.shieldbom/vuln.db`. The CLI warns at 7
  days of age and refuses at 30 days without `--allow-stale`.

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
- [Release workflow `release.yml`](../../../.github/workflows/release.yml)
- [CI workflow `ci.yml`](../../../.github/workflows/ci.yml)
- [`scripts/verify_elf_hardening.sh`](../../../scripts/verify_elf_hardening.sh)
- [ELF hardening check README](../../../scripts/verify_elf_hardening.README.md)
- [`crates/shieldbom-server/src/main.rs`](../../../crates/shieldbom-server/src/main.rs)
