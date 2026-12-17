# 4. Solution strategy

| Goal or constraint               | Approach                                                                                                                                        | Details    |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- | ---------- |
| Reuse one analysis engine        | All parsing, matching, license checks and reports live in the library `bomscan-core`. The CLI and the server depend on it.                      | Section 5  |
| Correctness over a clean look    | Every failed or impossible lookup becomes a `ScanGap`. A report with gaps is incomplete and exits with code 2.                                  | Section 8  |
| Best data source per component   | Components are routed by PURL type and namespace. OSV.dev answers the ecosystems it covers; NVD answers the rest. `--nvd` queries NVD for all.  | Section 6  |
| Merge, then enrich               | Results from OSV.dev and NVD are merged per component and CVE. The CISA KEV catalogue then marks known exploited CVEs.                          | Section 6  |
| Offline capability               | A local SQLite database, filled by `db update`, serves `scan --offline`. `db export` and `db import` move it to air-gapped hosts.               | Section 7  |
| Safe handling of untrusted input | Size and count limits, rejection of XML DOCTYPE and ENTITY, name sanitization, ANSI stripping, HTML escaping by Tera.                           | Section 8  |
| Self-contained binary            | rustls with *ring* and bundled roots, bundled SQLite, static musl build for `aarch64`. No runtime dependency on OS libraries for TLS or SQLite. | Section 7  |
| Defense in depth for C code      | mimalloc in secure mode as the global allocator. Stack protector flags for C code built by build scripts. ELF hardening verified in CI.         | Section 9  |
| CI integration                   | Stable exit codes, SARIF 2.1.0 output, SVG badge, and `bomscan init` to generate a workflow.                                                    | Section 3  |
| Small optional backend           | An `axum` service with a single SQLite file, API-key authentication and per-account scan storage.                                               | Section 5  |
| Evidence through testing         | Unit, property, fuzz, Kani, Miri, mutation, API and report tests run in CI.                                                                     | Section 10 |

## Technology decisions

| Concern          | Technology                                      |
| ---------------- | ----------------------------------------------- |
| Language         | Rust 2021                                       |
| CLI parsing      | `clap` 4 with derive and env features           |
| Async runtime    | `tokio` (multi-threaded runtime)                |
| HTTP client      | `reqwest` 0.13 with rustls, no default features |
| HTTP server      | `axum` 0.8                                      |
| Storage          | `rusqlite` 0.44, bundled SQLite                 |
| File writes      | `cap-std` 4 directory capabilities (ADR-10)     |
| JSON and XML     | `serde`, `serde_json`, `quick-xml` 0.42         |
| HTML templates   | `tera` 2                                        |
| Hashing (server) | `sha2` (SHA-256 of API keys)                    |
| Random (server)  | `rand` 0.10 thread-local CSPRNG                 |
| Allocator        | `mimalloc` with the `secure` feature            |

## References

Method:

- [arc42 overview](https://arc42.org/overview)
- [arc42 documentation: section 4, solution strategy](https://docs.arc42.org/section-4/)

Specifications and services:

- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)
- [OASIS SARIF 2.1.0 specification](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)

Libraries and tools:

- [clap](https://docs.rs/clap/latest/clap/)
- [tokio](https://docs.rs/tokio/latest/tokio/)
- [reqwest](https://docs.rs/reqwest/latest/reqwest/)
- [axum: the HTTP framework of the server](https://docs.rs/axum/latest/axum/)
- [cap-std](https://docs.rs/cap-std/latest/cap_std/)
- [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/)
- [serde](https://docs.rs/serde/latest/serde/)
- [serde_json](https://docs.rs/serde_json/latest/serde_json/)
- [quick-xml](https://docs.rs/quick-xml/latest/quick_xml/)
- [Tera template engine](https://keats.github.io/tera/)
- [sha2](https://docs.rs/sha2/latest/sha2/)
- [rand](https://docs.rs/rand/latest/rand/)
- [rustls](https://docs.rs/rustls/latest/rustls/)
- [ring](https://docs.rs/ring/latest/ring/)
- [mimalloc: the allocator and its secure mode](https://github.com/microsoft/mimalloc)

Related documents in this repository:

- [Section 3: context and scope](03-context-and-scope.md)
- [Section 5: building block view](05-building-block-view.md)
- [Section 6: runtime view](06-runtime-view.md)
- [Section 7: deployment view](07-deployment-view.md)
- [Section 8: cross-cutting concepts](08-cross-cutting-concepts.md)
- [Section 9: architectural decisions](09-architectural-decisions.md)
- [Section 10: quality requirements](10-quality-requirements.md)
- [Workspace manifest `Cargo.toml`](../../../Cargo.toml)
