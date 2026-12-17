# Validation Architecture

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.

> OWASP ASVS 5.0.0 V1.1 + V2.1. Last updated: 2026-12-16T05:00:00Z · Owner:
> bomscan maintainers · Source state: commit `d22ef42`.

This document records how bomscan 0.3.8 decodes, validates, limits and encodes
untrusted data. It covers the `bomscan` CLI with `bomscan-core` and the
`bomscan-server` HTTP API. Every rule below is taken from the code; gaps are
marked as such and point to the threat model findings.

Untrusted inputs:

- CLI: the SBOM file, command-line arguments and environment variables, an
  imported database file, and the answers of OSV.dev, NVD and CISA KEV.
- Server: every HTTP request (headers, path, query string, JSON body).

## 1. Canonicalization & decoding (V1.1.1)

- SBOM file: opened once with `std::fs::File::open`. The size is taken from the
  open file, and the content is read from the same handle by `read_capped`,
  which stops one byte past the 50 MiB limit and rejects text that is not valid
  UTF-8. The size check and the read therefore see the same file, and a file
  that grows after the check is not read without bound
  (`crates/bomscan-core/src/parser/mod.rs`, `parse_sbom`).
- JSON SBOMs: decoded by `serde_json` into typed structs, which also resolves
  JSON string escapes. When the file name does not identify the format,
  `detect_format` parses the content once into a `serde_json::Value` to find
  `spdxVersion` or `bomFormat`, and the format parser then decodes it again.
  Both passes decode the same bytes with the same decoder, so the result is
  identical; no validation runs between them.
- XML SBOMs: any `<!DOCTYPE` or `<!ENTITY` is rejected (case-insensitive) before
  decoding. quick-xml then resolves the predefined entities and CDATA once
  during deserialization.
- SPDX tag-value: lines are split on the first `:` and trimmed; no further
  decoding.
- PURL qualifiers: only the `upstream` qualifier of a `deb` PURL is
  percent-decoded, once, by `percent_decode` in
  `crates/bomscan-core/src/vuln/osv.rs`; invalid escapes are kept as written.
- Component names: after decoding, `sanitize_component_name` removes `../`,
  `..\` and leading `/` or `\` in a loop until none remain, in both the SPDX and
  the CycloneDX parsers.
- Server: axum decodes the JSON body (`Json` extractor), the path segment
  (`Path`) and the query string (`Query`) exactly once, before the handlers
  check any value. The `Authorization` header must be visible ASCII (`to_str`),
  otherwise the request is rejected.

## 2. Input validation rules (V2.1.1)

| Data item              | Source (endpoint / field)            | Expected structure                                | Rule (allowlist / format / range)                                                                                                                                          | Rejected on failure?                   |
| ---------------------- | ------------------------------------ | ------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------- |
| SBOM file size         | `scan`, `validate` FILE              | Regular file                                      | At most 50 MiB (52,428,800 bytes)                                                                                                                                          | Yes, error before read                 |
| SBOM encoding          | FILE content                         | UTF-8 text                                        | `read_to_string`                                                                                                                                                           | Yes                                    |
| SBOM format            | File name or content                 | SPDX 2.3 JSON or tag-value, CycloneDX JSON or XML | Suffix allowlist (`.spdx.json`, `.spdx`, `.spdx.tv`, `.cdx.json`, `.bom.json`, `.cdx.xml`, `.bom.xml`), else content markers                                               | Yes, `UnsupportedFormat`               |
| SBOM structure         | FILE content                         | Format schema subset                              | Typed `serde` / quick-xml deserialization                                                                                                                                  | Yes, parse error                       |
| XML declarations       | CycloneDX XML                        | No DTD                                            | Deny `<!DOCTYPE` and `<!ENTITY`                                                                                                                                            | Yes                                    |
| Component count        | Parsed SBOM                          | List                                              | At most 100,000                                                                                                                                                            | Yes, `TooManyComponents`               |
| Component name         | SBOM `name`                          | Plain text                                        | Traversal sequences and leading separators removed                                                                                                                         | No, sanitized                          |
| CycloneDX spec version | `specVersion`                        | `1.4` to `1.7`                                    | Unknown values are shown as 1.4                                                                                                                                            | No, normalized                         |
| Output format          | `--format`                           | Enum                                              | clap `ValueEnum` allowlist                                                                                                                                                 | Yes, usage error                       |
| Severity filter        | `--severity`                         | Enum `critical`, `high`, `medium`, `low`, `none`  | clap `ValueEnum`                                                                                                                                                           | Yes, usage error                       |
| NVD API key            | `BOMSCAN_NVD_API_KEY`                | Header-safe token                                 | Trimmed; must be a valid header value and not empty                                                                                                                        | No, warned and ignored                 |
| Server URL             | `--server`, `BOMSCAN_SERVER_URL`     | URL                                               | No validation; any scheme accepted (gap, FIND-15)                                                                                                                          | Only if the request fails              |
| Imported database      | `db import` FILE                     | bomscan SQLite file                               | Opens as SQLite and has `vulnerabilities` and `metadata` tables; no integrity check (gap, FIND-17)                                                                         | Yes, on structure                      |
| Output path            | `--badge` PATH, `db export` OUTPUT   | Path that ends in a file name                     | `capfs::split_output_path`: not empty, not a root, no trailing separator, `.` or `..`; written through a `cap_std` `Dir` for the parent, so a symlink out of it is refused | Yes, error before write                |
| Offline database age   | `metadata.last_updated`              | RFC 3339 or `YYYY-MM-DD`                          | Younger than 30 days unless `--allow-stale`                                                                                                                                | Yes, scan refused                      |
| Request body           | `POST` routes                        | JSON, `Content-Type: application/json`            | axum `Json` extractor, at most 2 MiB                                                                                                                                       | Yes, 4xx                               |
| Email                  | `POST /api/v1/auth/register` `email` | Email address                                     | Not empty and contains `@`; no length or format check (gap)                                                                                                                | Yes, 400 `invalid email`               |
| Email uniqueness       | `email`                              | Unique                                            | `SELECT` check plus `UNIQUE` column constraint                                                                                                                             | Yes, 400                               |
| API key                | `Authorization` header               | `Bearer <key>`                                    | Prefix `Bearer` followed by one space; SHA-256 must match a row with `revoked_at IS NULL`                                                                                  | Yes, 401                               |
| Scan report            | `POST /api/v1/scans` body            | `AnalysisReport`                                  | Typed `serde` deserialization; unknown fields ignored; values not checked further (gap, FIND-10)                                                                           | Yes, on type errors                    |
| Scan id                | `GET /api/v1/scans/{id}`             | UUID                                              | Any string accepted; used only as a bound SQL parameter                                                                                                                    | No, unknown ids give 404               |
| Paging                 | `limit`, `offset` query              | Integers                                          | Must parse as `i64`; `limit` clamped to 1..=100 (default 20), `offset` to at least 0                                                                                       | Parse errors: yes, 400; range: clamped |

## 3. Combined / contextual consistency (V2.1.2)

| Combined items                             | Consistency rule                                                                                                                                       |
| ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Component version + advisory version range | `is_version_affected` compares the component version with the stored affected ranges before an offline match counts; an empty range counts as affected |
| Component PURL + offline advisory PURL     | Match on the PURL without version through `LIKE 'prefix%'`; no name boundary and no escaping of `%` and `_` (gap, FIND-24)                             |
| `deb` PURL + `upstream` qualifier          | The binary package is rewritten to its source package before the OSV query                                                                             |
| CycloneDX document + `specVersion`         | The version only selects the format label; unknown versions are shown as 1.4                                                                           |
| Uploaded report counters + report findings | Not checked: `stats` are stored as sent (gap, FIND-10)                                                                                                 |
| Scan id + account                          | Every read filters on the account of the authenticated key (`WHERE id = ?1 AND account_id = ?2`)                                                       |

## 4. Business-logic limits (V2.1.3)

| Limit                             | Per-user value               | Global value                                                                                                  | Enforced where                        |
| --------------------------------- | ---------------------------- | ------------------------------------------------------------------------------------------------------------- | ------------------------------------- |
| SBOM file size                    | —                            | 50 MiB per file                                                                                               | `parse_sbom`                          |
| Components per SBOM               | —                            | 100,000                                                                                                       | `parse_sbom`                          |
| OSV result pages per query        | —                            | 10, then a scan gap                                                                                           | `crates/bomscan-core/src/vuln/osv.rs` |
| NVD result pages per query        | —                            | 5                                                                                                             | `crates/bomscan-core/src/vuln/nvd.rs` |
| NVD attempts per request          | —                            | 3 for retryable errors                                                                                        | `nvd.rs`                              |
| Outbound timeouts                 | —                            | OSV and KEV 10 s connect / 30 s total; NVD 10 s / 60 s; `db update` 30 s; `--sync` upload none (gap, FIND-15) | Client builders                       |
| Offline database age              | —                            | 30 days unless `--allow-stale`                                                                                | `crates/bomscan-cli/src/main.rs`      |
| Request body size                 | —                            | 2 MiB (axum default, not overridden)                                                                          | axum `Json` extractor                 |
| Page size for `GET /api/v1/scans` | 1 to 100, default 20         | —                                                                                                             | `page_bounds`                         |
| Registrations                     | None (gap, FIND-01)          | None                                                                                                          | —                                     |
| Stored scans per account          | None (gap, FIND-08)          | None                                                                                                          | —                                     |
| Request rate                      | None (gap, FIND-01, FIND-02) | None                                                                                                          | —                                     |
| Accounts per email                | 1                            | —                                                                                                             | `UNIQUE` on `accounts.email`          |

## 5. Output encoding (V1.1.2)

| Output sink / context             | Encoding applied                                                                                      | Applied as final step by                                                  |
| --------------------------------- | ----------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| HTML and CRA reports              | HTML entity escaping (Tera autoescape for templates named `.html`; no `safe` filter in the templates) | Tera at render time                                                       |
| Terminal table output             | ANSI escape sequences removed, other control characters replaced by spaces                            | `strip_ansi` and `single_line` in `crates/bomscan-core/src/report/mod.rs` |
| JSON and SARIF reports            | JSON string escaping                                                                                  | `serde_json` serializer                                                   |
| SVG badge                         | Only numbers and fixed labels are inserted                                                            | `crates/bomscan-core/src/report/badge.rs`                                 |
| SQL (server and offline database) | Bound parameters (`rusqlite::params!`); LIKE wildcards not escaped (FIND-24)                          | rusqlite driver                                                           |
| OSV request body                  | JSON serialization                                                                                    | reqwest `json`                                                            |
| NVD request query                 | URL query encoding                                                                                    | reqwest `query`                                                           |
| Server JSON responses             | JSON string escaping; internal error text passed through unfiltered (gap, FIND-05)                    | axum `Json`                                                               |
| Shell                             | Not applicable: bomscan starts no external processes                                                  | —                                                                         |

## Deviations from the ndaal baseline

| Baseline                                              | bomscan state                                                                                                                     |
| ----------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| Positive validation of type, length, format and range | Met for SBOM size, count, formats and enums; not met for email (no length or format rule), server URL and uploaded report content |
| Parameterized SQL                                     | Met everywhere; LIKE patterns are built from unescaped input (FIND-24)                                                            |
| Context-aware output encoding                         | Met for HTML, terminal, JSON, SARIF                                                                                               |
| Safe deserialization                                  | Met: typed `serde_json` and quick-xml with DTDs rejected; no native-object deserialization                                        |
| Per-user business limits                              | Not met on the server: no quota and no rate limit                                                                                 |

## References

- [OWASP ASVS 5.0.0](https://owasp.org/www-project-application-security-verification-standard/)
- [OWASP Input Validation Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Input_Validation_Cheat_Sheet.html)
- [SPDX 2.3 specification](https://spdx.github.io/spdx-spec/v2.3/)
- [CycloneDX specification](https://cyclonedx.org/specification/overview/)
- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)
- [axum documentation](https://docs.rs/axum/0.8/axum/)
- [Tera template engine](https://keats.github.io/tera/)
- [serde_json documentation](https://docs.rs/serde_json/)
- [quick-xml documentation](https://docs.rs/quick-xml/)
- [Traffic Light Protocol 2.0 (FIRST)](https://www.first.org/tlp/)
- [STRIDE-A threat model](../threat-model/stride.md)
- [Cryptographic inventory](cryptographic-inventory.md)

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.
