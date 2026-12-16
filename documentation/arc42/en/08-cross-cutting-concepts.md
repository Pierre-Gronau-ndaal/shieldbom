# 8. Cross-cutting concepts

## Domain model

| Type             | Meaning                                                                                           |
| ---------------- | ------------------------------------------------------------------------------------------------- |
| `Component`      | Name, version, supplier, CPE, PURL, licenses, hashes and source format of one SBOM entry.         |
| `ParsedSbom`     | The components of one SBOM and the detected `SourceFormat`.                                       |
| `VulnMatch`      | One CVE for one component, with severity, CVSS score, affected versions, fixed version, KEV data. |
| `VulnSource`     | Origin of a match: `Nvd`, `Osv` or `LocalDb`.                                                     |
| `LicenseIssue`   | `CopyleftDetected`, `UnknownLicense` or `MissingLicense` for one component.                       |
| `ScanGap`        | A lookup that failed or was not possible: component, source and reason.                           |
| `AnalysisReport` | All of the above plus statistics, the offline flag, unverified components and the disclaimer.     |

## Scan completeness

Completeness is a first-class concept. `AnalysisReport::is_complete` is true
only when there are no scan gaps, and an incomplete report always gives exit
code 2. Gaps come from these cases:

- The component has no PURL or no version for an OSV.dev query.
- A request fails with a transport error or an HTTP error status.
- A source is given up after 3 consecutive unreachable-host failures.
- The CISA KEV catalogue cannot be loaded while there are findings.

The CLI prints up to 10 gaps on standard error with the text `SCAN INCOMPLETE`.
Debian and Ubuntu binary packages without source package information are listed
separately as unverified.

## Security of input handling

| Threat                           | Measure                                                                                                | Code                              |
| -------------------------------- | ------------------------------------------------------------------------------------------------------ | --------------------------------- |
| Memory exhaustion by large input | File size limit of 50 MB before reading, limit of 100,000 components after parsing.                    | `parser/mod.rs`                   |
| XML external entities            | Reject any XML input that contains `<!DOCTYPE` or `<!ENTITY` (case-insensitive).                       | `parser/cyclonedx.rs`             |
| Path traversal in names          | `sanitize_component_name` removes `../` and `..\` until stable and strips leading separators.          | `parser/mod.rs`                   |
| Terminal escape injection        | Strip ANSI sequences and replace control characters with spaces in table output and in scan-gap lines. | `report/mod.rs`                   |
| HTML injection in reports        | Tera autoescaping in the HTML and CRA templates.                                                       | `report/html.rs`, `report/cra.rs` |
| Malicious database import        | Check for a SQLite file with the `vulnerabilities` and `metadata` tables before the copy.              | `db/mod.rs`                       |

## Transport security

All outbound HTTPS requests use `http::client_builder`. It installs *ring* as
the rustls crypto provider and trusts only the Mozilla root certificates from
`webpki-root-certs`. The OS trust store is never read. The NVD API key is sent
as a header that `reqwest` marks as sensitive.

## Authentication on the server

- API keys have the form `sk_live_` plus 40 hex characters from the `rand`
  thread-local CSPRNG.
- The server stores the SHA-256 hash and a 15-character prefix, never the raw
  key.
- `require_api_key` accepts only `Authorization: Bearer <key>` and only keys
  with `revoked_at IS NULL`.
- Every scan query filters by the account ID of the key.

![Server data model (Mermaid)](../diagrams/server-data-model-mermaid.svg)

The PlantUML rendering of the same view is
[server-data-model-plantuml.svg](../diagrams/server-data-model-plantuml.svg).

## Error handling

- The library returns `anyhow::Result` and uses `ShieldBomError` for typed
  causes such as `InputTooLarge`, `TooManyComponents` and `MaliciousXml`.
- The server maps `ApiError` to HTTP 400, 401, 404 or 500. The body is
  `{"error": "<message>"}`. SQLite errors become 500; JSON errors become 400.
- The CLI writes errors and warnings to standard error.

## Memory safety and hardening

- Both binaries use mimalloc in secure mode as the global allocator.
- C code from build scripts (bundled SQLite, mimalloc, *ring*) is compiled with
  `-fstack-protector-strong` on the Linux targets.
- Linux binaries are linked with PIE, Full RELRO and a non-executable stack.
- The release profile enables `overflow-checks` and `panic = "abort"`.

## Logging

Both binaries initialize `tracing_subscriber` with the filter from `RUST_LOG`.
The library logs query progress with `tracing::info!` and a failed KEV download
with `tracing::warn!`.

## Testing concept

The CI workflow `ci.yml` runs on each push to `master` and on each pull request.
The workflow `deep-testing.yml` runs nightly and on demand.

| Level                   | Tool and location                                                                                  |
| ----------------------- | -------------------------------------------------------------------------------------------------- |
| Unit and integration    | `cargo test --workspace --all-targets` and doc tests (CI job `Test`)                               |
| Property tests          | `proptest` in `crates/shieldbom-core/tests/`, plus a long sweep in `deep-testing.yml`              |
| Fuzzing                 | cargo-fuzz, honggfuzz, AFL++ and test-fuzz targets for the four parsers                            |
| Formal and UB checks    | Kani proofs and Miri on pure modules (`deep-testing.yml`)                                          |
| Mutation testing        | cargo-mutants on `shieldbom-core`, score floor 90 % (`deep-testing.yml`)                           |
| Benchmarks              | criterion bench `sbom` in `crates/shieldbom-core/benches/`                                         |
| API tests               | Bruno collection in `test/bruno` against a running server (CI job)                                 |
| Report tests            | Playwright and axe in `test/playwright` on rendered HTML reports (CI job)                          |
| Live known-answer tests | `crates/shieldbom-cli/tests/known_answer_live.rs` against OSV.dev, NVD and KEV; ignored by default |

## References

Method:

- [arc42 overview](https://arc42.org/overview)
- [arc42 documentation: section 8, cross-cutting concepts](https://docs.arc42.org/section-8/)

Specifications and guidance:

- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)
- [OWASP XML External Entity Prevention Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/XML_External_Entity_Prevention_Cheat_Sheet.html)
- [NIST FIPS 180-4: the SHA-256 hash function](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)

Libraries:

- [rustls](https://docs.rs/rustls/latest/rustls/)
- [ring](https://docs.rs/ring/latest/ring/)
- [webpki-root-certs](https://docs.rs/webpki-root-certs/latest/webpki_root_certs/)
- [reqwest](https://docs.rs/reqwest/latest/reqwest/)
- [rand](https://docs.rs/rand/latest/rand/)
- [Tera template engine](https://keats.github.io/tera/)
- [anyhow](https://docs.rs/anyhow/latest/anyhow/)
- [thiserror](https://docs.rs/thiserror/latest/thiserror/)
- [mimalloc: the allocator and its secure mode](https://github.com/microsoft/mimalloc)
- [tracing](https://docs.rs/tracing/latest/tracing/)
- [tracing-subscriber `EnvFilter` (`RUST_LOG` syntax)](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
- [SQLite result and error codes](https://www.sqlite.org/rescode.html)

Test tools:

- [proptest book](https://proptest-rs.github.io/proptest/)
- [Rust Fuzz Book: cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)
- [honggfuzz](https://github.com/google/honggfuzz)
- [AFL++ documentation](https://aflplus.plus/docs/)
- [test-fuzz](https://github.com/trailofbits/test-fuzz)
- [Kani Rust Verifier documentation](https://model-checking.github.io/kani/)
- [Miri](https://github.com/rust-lang/miri)
- [cargo-mutants documentation](https://mutants.rs/)
- [Criterion.rs user guide](https://bheisler.github.io/criterion.rs/book/)
- [Bruno CLI documentation](https://docs.usebruno.com/bru-cli/overview)
- [Playwright test documentation](https://playwright.dev/docs/intro)
- [axe-core for Playwright](https://playwright.dev/docs/accessibility-testing)
- [Mermaid documentation](https://mermaid.js.org/)
- [PlantUML](https://plantuml.com/)

Related documents in this repository:

- [Developer guide](../../Developer_Guide.md)
- [Test sequences](../../Test_Sequences.md)
- [Troubleshooting guide](../../Troubleshooting_Guide.md)
- [Server data model diagram (Mermaid source)](../diagrams/server-data-model-mermaid.mmd)
- [`crates/shieldbom-core/src/models.rs`](../../../crates/shieldbom-core/src/models.rs)
- [`crates/shieldbom-core/src/parser/`](../../../crates/shieldbom-core/src/parser/)
- [`crates/shieldbom-core/src/report/`](../../../crates/shieldbom-core/src/report/)
- [`crates/shieldbom-core/src/http.rs`](../../../crates/shieldbom-core/src/http.rs)
- [`crates/shieldbom-core/src/db/mod.rs`](../../../crates/shieldbom-core/src/db/mod.rs)
- [`crates/shieldbom-server/src/routes/mod.rs`](../../../crates/shieldbom-server/src/routes/mod.rs)
- [`crates/shieldbom-server/src/errors.rs`](../../../crates/shieldbom-server/src/errors.rs)
- [`crates/shieldbom-cli/tests/known_answer_live.rs`](../../../crates/shieldbom-cli/tests/known_answer_live.rs)
- [CI workflow `ci.yml`](../../../.github/workflows/ci.yml)
- [Deep-testing workflow `deep-testing.yml`](../../../.github/workflows/deep-testing.yml)
- [Bruno API suite README](../../../test/bruno/run.README.md)
- [Playwright report suite README](../../../test/playwright/run.README.md)
