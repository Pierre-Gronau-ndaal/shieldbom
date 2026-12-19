# 6. Runtime view

## Scenario 1: online scan

Command: `bomscan scan FILE` without `--offline`.

![Online scan (Mermaid)](../diagrams/scan-runtime-mermaid.svg)

The PlantUML rendering of the same view is
[scan-runtime-plantuml.svg](../diagrams/scan-runtime-plantuml.svg).

01. The CLI checks that `--sync` has an API key. Without one it stops with an
    error.
02. `parser::parse_sbom` reads the file. Files larger than 50 MB, unknown
    formats and SBOMs with more than 100,000 components are rejected. The CLI
    exits with code 2 on a parse error or an SBOM without components.
03. `vuln::match_vulnerabilities` routes each component:
    - A PURL type that OSV.dev covers (for example `cargo`, `npm`, `pypi`,
      `maven`, `golang`) or a confirmed distribution namespace (`deb/debian`,
      `deb/ubuntu`, `rpm/redhat`, `rpm/rocky-linux`, `rpm/suse`) goes to
      OSV.dev.
    - A component without a PURL, or with a PURL that OSV.dev does not cover,
      goes to NVD.
    - A Debian or Ubuntu PURL without a usable `upstream` qualifier goes to
      both.
    - With `--nvd`, every component also goes to NVD.
04. The OSV.dev and NVD clients query one component at a time. NVD requests wait
    between calls to stay inside the rate limit. Each failure becomes a
    `ScanGap`. After 3 consecutive unreachable-host failures, a source is given
    up and the remaining components are recorded as gaps without a query.
05. Results are merged per component and CVE. NVD wins for the CVSS score;
    OSV.dev wins for the fixed version.
06. The CISA KEV catalogue is downloaded once. Matching CVEs get `in_kev` and
    the KEV due date. If the download fails and there are findings, the scan
    gets a gap.
07. `license::check` adds license issues.
08. `report::render_with_product` writes the report in the selected format to
    standard output. The disclaimer goes to standard error.
09. With `--badge PATH` the CLI writes an SVG badge. With `--sync` it uploads
    the report (scenario 3).
10. The exit code is 2 if there is any gap, 1 if a vulnerability is at or above
    the `--severity` threshold or a license issue exists, otherwise 0.

## Scenario 2: offline scan

Command: `bomscan scan FILE --offline`.

1. `db::staleness_days` reads `last_updated` from `~/.bomscan/vuln.db`. At 30
   days or more the CLI exits with code 2 unless `--allow-stale` is set. At 7
   days or more it prints a warning.
2. Parsing is the same as in scenario 1.
3. `db::lookup_offline` matches components by PURL prefix and by package name in
   the local database. If the database file does not exist, the scan fails with
   an instruction to run `bomscan db update`.
4. NVD, OSV.dev and the KEV catalogue are not contacted. The CLI prints a note
   that a clean offline result is not a complete scan.

## Scenario 3: registration and scan upload

![Registration and upload (Mermaid)](../diagrams/sync-runtime-mermaid.svg)

The PlantUML rendering of the same view is
[sync-runtime-plantuml.svg](../diagrams/sync-runtime-plantuml.svg).

1. A client sends `POST /api/v1/auth/register` with an email address. The server
   rejects an empty address, an address without `@` and a duplicate address with
   HTTP 400.
2. The server creates an `acc_<uuid>` account and an API key
   `sk_live_<40 hex characters>`. It stores only the SHA-256 hash and the
   15-character prefix. The raw key is returned once.
3. `bomscan scan FILE --sync --api-key KEY` posts the `AnalysisReport` JSON to
   `{server}/api/v1/scans` with `Authorization: Bearer KEY`.
4. The middleware `require_api_key` hashes the token and looks up a key that is
   not revoked. A missing, malformed or unknown key gives HTTP 401.
5. The handler stores the summary counts and the complete report JSON in the
   `scans` table and returns the scan ID and the counts.
6. `GET /api/v1/scans` and `GET /api/v1/scans/{id}` return only the scans of the
   authenticated account.

## Scenario 4: air-gapped transfer

1. On a host with internet access, `bomscan db update` queries OSV.dev for a
   fixed list of seed packages, follows every result page and writes `vuln.db`
   in one transaction. It moves `last_updated` only when every package was
   fetched completely, and exits with code 2 otherwise.
2. `bomscan db export OUTPUT` copies the database and prints record counts.
3. The file is moved to the air-gapped host.
4. `bomscan db import FILE` checks that the file is a SQLite database with the
   `vulnerabilities` and `metadata` tables and a schema version it can read,
   then copies it to `~/.bomscan/vuln.db`.
5. `bomscan scan FILE --offline` uses the imported database (scenario 2).

## References

Method:

- [arc42 overview](https://arc42.org/overview)
- [arc42 documentation: section 6, runtime view](https://docs.arc42.org/section-6/)

Specifications and services:

- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)
- [FIRST CVSS specification](https://www.first.org/cvss/specification-document)
- [NIST FIPS 180-4: the SHA-256 hash function](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)

Libraries and tools:

- [Mermaid documentation](https://mermaid.js.org/)
- [PlantUML](https://plantuml.com/)
- [SQLite documentation](https://sqlite.org/docs.html)

Related documents in this repository:

- [bomscan reference: commands, options and HTTP API](../../../REFERENCE.md)
- [User guide](../../User_Guide.md)
- [Administrator guide](../../Administrator_Guide.md)
- [Online scan diagram (Mermaid source)](../diagrams/scan-runtime-mermaid.mmd)
- [Registration and upload diagram (Mermaid source)](../diagrams/sync-runtime-mermaid.mmd)
- [`crates/bomscan-core/src/parser/mod.rs`](../../../crates/bomscan-core/src/parser/mod.rs)
- [`crates/bomscan-core/src/vuln/mod.rs`](../../../crates/bomscan-core/src/vuln/mod.rs)
- [`crates/bomscan-core/src/license/mod.rs`](../../../crates/bomscan-core/src/license/mod.rs)
- [`crates/bomscan-core/src/report/mod.rs`](../../../crates/bomscan-core/src/report/mod.rs)
- [`crates/bomscan-core/src/db/mod.rs`](../../../crates/bomscan-core/src/db/mod.rs)
- [`crates/bomscan-server/src/routes/auth.rs`](../../../crates/bomscan-server/src/routes/auth.rs)
- [`crates/bomscan-server/src/routes/scans.rs`](../../../crates/bomscan-server/src/routes/scans.rs)
- [`crates/bomscan-server/src/db.rs`](../../../crates/bomscan-server/src/db.rs)
