# 3. Context and scope

## Business context

ShieldBOM has two deliverables: the `shieldbom` CLI and the optional
`shieldbom-server` API. The CLI does all the analysis. The server only stores
results that the CLI uploads.

![System context (Mermaid)](../diagrams/context-mermaid.svg)

The PlantUML rendering of the same view is
[context-plantuml.svg](../diagrams/context-plantuml.svg).

| Neighbor               | Input to ShieldBOM                             | Output from ShieldBOM                                            |
| ---------------------- | ---------------------------------------------- | ---------------------------------------------------------------- |
| Developer or CI runner | Command line, SBOM file, environment variables | Report on standard output, messages on standard error, exit code |
| OSV.dev                | Vulnerability records per package URL (PURL)   | One query per component                                          |
| NVD API 2.0            | CVE records per CPE name or keyword            | Rate-limited queries for components that OSV does not cover      |
| CISA KEV catalogue     | List of known exploited CVEs with due dates    | One download per online scan                                     |
| `shieldbom-server`     | Scan ID and counts                             | Complete `AnalysisReport` as JSON (`--sync`)                     |
| API client             | Registration request, scan queries             | API key, stored scans of the account                             |

## Technical context

| Interface             | Protocol and endpoint                                                         | Code                                    |
| --------------------- | ----------------------------------------------------------------------------- | --------------------------------------- |
| OSV.dev query         | HTTPS `POST https://api.osv.dev/v1/query`, paged, at most 10 pages            | `crates/shieldbom-core/src/vuln/osv.rs` |
| NVD CVE API           | HTTPS `GET https://services.nvd.nist.gov/rest/json/cves/2.0`, at most 5 pages | `crates/shieldbom-core/src/vuln/nvd.rs` |
| CISA KEV feed         | HTTPS `GET` of `known_exploited_vulnerabilities.json` on `www.cisa.gov`       | `crates/shieldbom-core/src/vuln/kev.rs` |
| Local database update | HTTPS `POST https://api.osv.dev/v1/query` for seed packages and ecosystems    | `crates/shieldbom-core/src/db/mod.rs`   |
| Scan upload           | HTTPS or HTTP `POST {server}/api/v1/scans`, `Authorization: Bearer <key>`     | `crates/shieldbom-cli/src/main.rs`      |
| Server API            | Plain HTTP on `0.0.0.0:3000`, JSON bodies                                     | `crates/shieldbom-server/src/routes/`   |
| SBOM input            | Local file: SPDX JSON, SPDX tag-value, CycloneDX JSON, CycloneDX XML          | `crates/shieldbom-core/src/parser/`     |
| Local database        | SQLite file `~/.shieldbom/vuln.db` (from `HOME`)                              | `crates/shieldbom-core/src/db/mod.rs`   |

The CLI reads these environment variables:

| Variable                | Effect                                                                         |
| ----------------------- | ------------------------------------------------------------------------------ |
| `SHIELDBOM_API_KEY`     | Default for `--api-key`.                                                       |
| `SHIELDBOM_SERVER_URL`  | Default for `--server`. Without it the default is `https://api.shieldbom.com`. |
| `SHIELDBOM_NVD_API_KEY` | NVD API key, sent as the `apiKey` header. Shortens the request delay.          |
| `HOME`                  | Location of the local database directory `.shieldbom`.                         |
| `RUST_LOG`              | Log filter for `tracing`.                                                      |

## Out of scope

- Generating SBOMs. ShieldBOM only reads SBOMs that other tools produce.
- Reachability analysis. A match means that a component version is listed as
  affected, not that the vulnerable code is used.
- Legal advice. The license check flags copyleft and unknown identifiers; the
  report carries a disclaimer.

## References

Method:

- [arc42 overview](https://arc42.org/overview)
- [arc42 documentation: section 3, context and scope](https://docs.arc42.org/section-3/)

Specifications and services:

- [SPDX 2.3 specification](https://spdx.github.io/spdx-spec/v2.3/)
- [CycloneDX specification overview](https://cyclonedx.org/specification/overview/)
- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: CPE 2.3 naming specification](https://csrc.nist.gov/pubs/ir/7695/final)
- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)

Libraries and tools:

- [Mermaid documentation](https://mermaid.js.org/)
- [PlantUML](https://plantuml.com/)
- [SQLite documentation](https://sqlite.org/docs.html)
- [tracing-subscriber `EnvFilter` (`RUST_LOG` syntax)](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)

Related documents in this repository:

- [ShieldBOM reference: commands, options and HTTP API](../../../REFERENCE.md)
- [User guide](../../User_Guide.md)
- [System context diagram (Mermaid source)](../diagrams/context-mermaid.mmd)
- [System context diagram (PlantUML source)](../diagrams/context-plantuml.puml)
- [`crates/shieldbom-core/src/vuln/osv.rs`](../../../crates/shieldbom-core/src/vuln/osv.rs)
- [`crates/shieldbom-core/src/vuln/nvd.rs`](../../../crates/shieldbom-core/src/vuln/nvd.rs)
- [`crates/shieldbom-core/src/vuln/kev.rs`](../../../crates/shieldbom-core/src/vuln/kev.rs)
- [`crates/shieldbom-core/src/db/mod.rs`](../../../crates/shieldbom-core/src/db/mod.rs)
- [`crates/shieldbom-core/src/parser/`](../../../crates/shieldbom-core/src/parser/)
- [`crates/shieldbom-cli/src/main.rs`](../../../crates/shieldbom-cli/src/main.rs)
- [`crates/shieldbom-server/src/routes/`](../../../crates/shieldbom-server/src/routes/)
