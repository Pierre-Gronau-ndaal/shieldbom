# 1. Introduction and goals

This document describes the architecture of ShieldBOM 0.3.5. The structure
follows the [arc42](https://arc42.org/overview) template. Every statement is
derived from the source code in `crates/`, the workspace `Cargo.toml` and the
GitHub Actions workflows in `.github/workflows/`.

## Requirements overview

ShieldBOM is a command-line tool that reads a Software Bill of Materials (SBOM)
and reports known vulnerabilities and license issues for the listed components.
The target audience is software for embedded and IoT devices.

The main functions are:

- Parse SBOMs in SPDX 2.3 (JSON and tag-value) and CycloneDX 1.4 to 1.7 (JSON
  and XML). The format is detected from the file name or the content.
- Match components against OSV.dev and the NVD API 2.0. Enrich the findings with
  the CISA Known Exploited Vulnerabilities (KEV) catalogue.
- Check component licenses: missing license, copyleft license, unknown license
  identifier.
- Render the result as a terminal table, JSON, SARIF 2.1.0, HTML, or an EU Cyber
  Resilience Act (CRA) report in HTML. Optionally write an SVG badge.
- Scan offline against a local SQLite vulnerability database. Export and import
  that database for air-gapped hosts.
- Generate a CI configuration (`shieldbom init`) for GitHub Actions or GitLab
  CI, plus a `shieldbom.toml` file.
- Upload scan results to a ShieldBOM server (`--sync`). The server
  (`shieldbom-server`) stores the results per account behind an API key.

The CLI exit code expresses the result: `0` for no findings above the threshold,
`1` for findings, `2` for an incomplete scan (`AnalysisReport::exit_code` in
`crates/shieldbom-core/src/models.rs`). The CLI also exits with `2` on an
unreadable SBOM and on a stale offline database. Other errors end with `1`;
section 11 lists this as risk R1.

## Quality goals

| Priority | Quality goal        | Motivation in the code                                                                                                                            |
| -------- | ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1        | Correctness         | A failed or impossible lookup is recorded as a scan gap and forces exit code 2. The tool never reports "no vulnerabilities" after a failed query. |
| 2        | Security            | Untrusted SBOM input is size-limited, XML DOCTYPE and ENTITY declarations are rejected, component names are sanitized, HTML output is escaped.    |
| 3        | Portability         | Static musl builds, rustls with bundled Mozilla roots, bundled SQLite. The binary does not depend on the host trust store or a system SQLite.     |
| 4        | Operability offline | The local database, `db export` and `db import` support hosts without internet access.                                                            |

## Stakeholders

| Role                           | Expectation                                                                          |
| ------------------------------ | ------------------------------------------------------------------------------------ |
| Firmware and IoT developers    | Find vulnerable and copyleft components in their SBOM before release.                |
| CI pipeline operators          | A stable exit code, SARIF output for code scanning, a generated workflow.            |
| Product security and CRA leads | A report that lists the evidence and marks missing product identification.           |
| Server operators               | A small API service with one SQLite file that stores uploaded scans.                 |
| Maintainers                    | Upstream project `kazu11max17/shieldbom`; this fork `Pierre-Gronau-ndaal/shieldbom`. |

## Architecture canvases

Two one-page summaries complement these sections:

- [Architecture Communication Canvas](../canvases/architecture-communication-canvas.md)
- [Architecture Inception Canvas](../canvases/architecture-inception-canvas.md)

## References

Method and templates:

- [arc42 overview](https://arc42.org/overview)
- [arc42 documentation: section 1, introduction and goals](https://docs.arc42.org/section-1/)
- [arc42 canvases](https://canvas.arc42.org/)
- [arc42 Architecture Communication Canvas](https://canvas.arc42.org/architecture-communication-canvas)
- [arc42 Architecture Inception Canvas](https://canvas.arc42.org/architecture-inception-canvas)

Specifications and services:

- [SPDX 2.3 specification](https://spdx.github.io/spdx-spec/v2.3/)
- [CycloneDX specification overview](https://cyclonedx.org/specification/overview/)
- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [OASIS SARIF 2.1.0 specification](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)
- [Regulation (EU) 2024/2847, the Cyber Resilience Act](https://eur-lex.europa.eu/eli/reg/2024/2847/oj)

Libraries and tools:

- [rustls](https://docs.rs/rustls/latest/rustls/)
- [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/)
- [SQLite documentation](https://sqlite.org/docs.html)
- [GitHub Actions documentation](https://docs.github.com/en/actions)
- [GitLab CI/CD documentation](https://docs.gitlab.com/ci/)

Related documents in this repository:

- [ShieldBOM reference: commands, options and HTTP API](../../../REFERENCE.md)
- [User guide](../../User_Guide.md)
- [Architecture Communication Canvas](../canvases/architecture-communication-canvas.md)
- [Architecture Inception Canvas](../canvases/architecture-inception-canvas.md)
- [Section 11: risks and technical debt](11-risks-and-technical-debt.md)
- [`crates/shieldbom-core/src/models.rs`](../../../crates/shieldbom-core/src/models.rs)
- [`crates/shieldbom-cli/src/init.rs`](../../../crates/shieldbom-cli/src/init.rs)
- [Workspace manifest `Cargo.toml`](../../../Cargo.toml)
- [GitHub Actions workflows](../../../.github/workflows/)
