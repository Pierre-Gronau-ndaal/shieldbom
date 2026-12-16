# STRIDE + Abuse Cases — Threat Analysis

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.

> This analysis uses the standard **STRIDE** methodology (Spoofing, Tampering,
> Repudiation, Information Disclosure, Denial of Service, Elevation of
> Privilege) extended with **Abuse Cases** (business logic abuse, workflow
> manipulation, feature misuse). The "A" column in tables below represents Abuse
> — a supplementary category covering threats where legitimate features are
> misused for unintended purposes. This is distinct from Elevation of Privilege
> (E), which covers authorization bypass.

## Exploitability Tiers

Threats are classified into three exploitability tiers based on the
prerequisites an attacker needs:

| Tier       | Label            | Prerequisites                                                                                                                 | Assignment Rule                                                                                                |
| ---------- | ---------------- | ----------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| **Tier 1** | Direct Exposure  | `None`                                                                                                                        | Exploitable by unauthenticated external attacker with NO prior access. The prerequisite field MUST say `None`. |
| **Tier 2** | Conditional Risk | Single prerequisite: `Authenticated User`, `Privileged User`, `Internal Network`, or single `{Boundary} Access`               | Requires exactly ONE form of access. The prerequisite field has ONE item.                                      |
| **Tier 3** | Defense-in-Depth | `Host/OS Access`, `Admin Credentials`, `{Component} Compromise`, `Physical Access`, or MULTIPLE prerequisites joined with `+` | Requires significant prior breach, infrastructure access, or multiple combined prerequisites.                  |

## Summary

| Component       | Link                                        | S     | T      | R     | I      | D     | E     | A     | Total  | T1    | T2    | T3     | Risk   |
| --------------- | ------------------------------------------- | ----- | ------ | ----- | ------ | ----- | ----- | ----- | ------ | ----- | ----- | ------ | ------ |
| BomscanCLI      | [BomscanCLI threats](#bomscancli)           | 1     | 1      | 0     | 2      | 2     | 0     | 0     | 6      | 0     | 0     | 6      | Medium |
| SbomFile        | [SbomFile threats](#sbomfile)               | 0     | 2      | 0     | 0      | 1     | 0     | 0     | 3      | 0     | 0     | 3      | Medium |
| VulnDB          | [VulnDB threats](#vulndb)                   | 0     | 2      | 0     | 0      | 0     | 0     | 1     | 3      | 0     | 0     | 3      | Medium |
| ReportFiles     | [ReportFiles threats](#reportfiles)         | 0     | 2      | 0     | 1      | 0     | 0     | 0     | 3      | 0     | 0     | 3      | Low    |
| BomscanServer   | [BomscanServer threats](#bomscanserver)     | 3     | 1      | 1     | 3      | 3     | 1     | 1     | 13     | 7     | 6     | 0      | High   |
| BomscanServerDB | [BomscanServerDB threats](#bomscanserverdb) | 0     | 1      | 0     | 2      | 0     | 0     | 0     | 3      | 0     | 0     | 3      | Medium |
| ReleaseWorkflow | [ReleaseWorkflow threats](#releaseworkflow) | 1     | 2      | 0     | 0      | 0     | 1     | 0     | 4      | 0     | 1     | 3      | High   |
| OSVAPI          | [OSVAPI threats](#osvapi)                   | 1     | 1      | 0     | 1      | 1     | 0     | 0     | 4      | 0     | 0     | 4      | Low    |
| NVDAPI          | [NVDAPI threats](#nvdapi)                   | 1     | 1      | 0     | 1      | 1     | 0     | 0     | 4      | 0     | 0     | 4      | Low    |
| CISAKEV         | [CISAKEV threats](#cisakev)                 | 1     | 1      | 0     | 0      | 1     | 0     | 0     | 3      | 0     | 0     | 3      | Low    |
| **Totals**      |                                             | **8** | **14** | **1** | **10** | **9** | **2** | **2** | **46** | **7** | **7** | **32** |        |

## BomscanCLI

**Trust Boundary:** OperatorHost **Role:** The `bomscan` binary with the linked
`bomscan-core` library: parses the SBOM, queries vulnerability sources, renders
reports and optionally uploads them. **Data Flows:** DF01, DF02, DF03, DF04,
DF05, DF06, DF07, DF08 **Pod Co-location:** N/A

### STRIDE-A Analysis

#### Tier 1 — Direct Exposure (No Prerequisites)

*No Tier 1 threats identified.*

#### Tier 2 — Conditional Risk

*No Tier 2 threats identified.*

#### Tier 3 — Defense-in-Depth

| ID     | Category               | Threat                                                                                                                                                                           | Prerequisites            | Affected Flow    | Mitigation                                                                                                      | Status    |
| ------ | ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------ | ---------------- | --------------------------------------------------------------------------------------------------------------- | --------- |
| T01.S  | Spoofing               | A person who can set `BOMSCAN_SERVER_URL` or `--server` in the CI environment points `--sync` at a host they control, which then receives the Bearer API key and the full report | Host/OS Access           | DF08             | None in code: `sync_to_server` accepts any URL, including `http://`                                             | Open      |
| T01.T  | Tampering              | SBOM strings with ANSI escape sequences or control characters rewrite the operator's terminal output                                                                             | SbomFile Compromise      | DF02, DF01       | `strip_ansi` and the control-character filter in `crates/bomscan-core/src/report/mod.rs`                        | Mitigated |
| T01.I  | Information Disclosure | An API key passed with `--api-key` is visible in process listings and in CI logs that echo commands                                                                              | Host/OS Access           | DF01             | `BOMSCAN_API_KEY` is accepted as an alternative, but the flag stays available                                   | Open      |
| T01.I2 | Information Disclosure | `--sync` without `--server` sends the full component inventory and findings to the default host `https://api.shieldbom.com`, which the deploying organization may not operate    | Host/OS Access           | DF08             | Upload is opt-in (`--sync`); the default URL is not                                                             | Open      |
| T01.D  | Denial of Service      | An oversized SBOM or one with very many components keeps the scan and the network lookups busy                                                                                   | SbomFile Compromise      | DF02, DF05, DF06 | 50 MiB file limit, 100,000 component limit, OSV paging capped at 10 pages, NVD at 5 pages, per-request timeouts | Mitigated |
| T01.D2 | Denial of Service      | The `--sync` upload client has no request timeout, so a stalled server keeps the CI job waiting                                                                                  | BomscanServer Compromise | DF08             | None: `sync_to_server` builds the client without `.timeout()`                                                   | Open      |

#### Categories Not Applicable

| Category               | Justification                                                                                                      |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------ |
| Repudiation            | The CLI acts only for the user who starts it; the shell or CI system records each run.                             |
| Elevation of Privilege | The CLI runs with the rights of the invoking user and performs no privilege change.                                |
| Abuse                  | A scan run has no multi-step business workflow; result-integrity abuse is analyzed under VulnDB and BomscanServer. |

## SbomFile

**Trust Boundary:** OperatorHost **Role:** The SBOM file that the operator
passes to `scan` or `validate`; its author can be a third party such as a
supplier. **Data Flows:** DF02 **Pod Co-location:** N/A

### STRIDE-A Analysis

#### Tier 1 — Direct Exposure (No Prerequisites)

*No Tier 1 threats identified.*

#### Tier 2 — Conditional Risk

*No Tier 2 threats identified.*

#### Tier 3 — Defense-in-Depth

| ID     | Category          | Threat                                                                                                                   | Prerequisites       | Affected Flow | Mitigation                                                                                                           | Status    |
| ------ | ----------------- | ------------------------------------------------------------------------------------------------------------------------ | ------------------- | ------------- | -------------------------------------------------------------------------------------------------------------------- | --------- |
| T02.T  | Tampering         | A CycloneDX XML file with a DOCTYPE or ENTITY declaration attempts entity expansion or external entity resolution        | SbomFile Compromise | DF02          | The XML parser rejects any `<!DOCTYPE` or `<!ENTITY` (case-insensitive) before parsing                               | Mitigated |
| T02.T2 | Tampering         | An SBOM author omits or renames components so that vulnerable code is not matched; the SBOM content is not authenticated | SbomFile Compromise | DF02          | None: no signature or attestation check on the SBOM                                                                  | Open      |
| T02.D  | Denial of Service | A very large file or a flood of components exhausts memory or time                                                       | SbomFile Compromise | DF02          | `parse_sbom` checks the file size with `metadata()` before reading (50 MiB) and rejects more than 100,000 components | Mitigated |

#### Categories Not Applicable

| Category               | Justification                                                                        |
| ---------------------- | ------------------------------------------------------------------------------------ |
| Spoofing               | The CLI reads the path the operator names; there is no remote origin to impersonate. |
| Repudiation            | Reading a file involves no actor whose actions need attribution.                     |
| Information Disclosure | The CLI only reads the file and does not transmit the raw file.                      |
| Elevation of Privilege | Parsing runs inside the CLI process with no privilege change.                        |
| Abuse                  | The file is passive input with no feature that can be misused.                       |

## VulnDB

**Trust Boundary:** OperatorHost **Role:** Local offline vulnerability database
`$HOME/.bomscan/vuln.db`, filled by `db update` or `db import` and read by
`scan --offline`. **Data Flows:** DF03 **Pod Co-location:** N/A

### STRIDE-A Analysis

#### Tier 1 — Direct Exposure (No Prerequisites)

*No Tier 1 threats identified.*

#### Tier 2 — Conditional Risk

*No Tier 2 threats identified.*

#### Tier 3 — Defense-in-Depth

| ID     | Category  | Threat                                                                                                                                                                                                             | Prerequisites       | Affected Flow | Mitigation                                                             | Status |
| ------ | --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------- | ------------- | ---------------------------------------------------------------------- | ------ |
| T03.T  | Tampering | `db import` installs any SQLite file that has `vulnerabilities` and `metadata` tables; a crafted file hides vulnerabilities from `scan --offline`                                                                  | Host/OS Access      | DF03          | Structure check only (`validate_bomscan_db`); no checksum or signature | Open   |
| T03.T2 | Tampering | `db update` writes a new `last_updated` value even when every OSV fetch failed, so stale data looks current                                                                                                        | OSVAPI Compromise   | DF03, DF05    | None: failures are only printed to stderr                              | Open   |
| T03.A  | Abuse     | The offline PURL match uses `LIKE 'prefix%'` with no name boundary and no escaping of `%` and `_`, so unrelated packages (for example `pkg:npm/lodash.merge` for `pkg:npm/lodash`) or a crafted PURL match records | SbomFile Compromise | DF02, DF03    | Version filter `is_version_affected` removes some false matches        | Open   |

#### Categories Not Applicable

| Category               | Justification                                                                                  |
| ---------------------- | ---------------------------------------------------------------------------------------------- |
| Spoofing               | The file is opened from a fixed path under the user's home directory; no identity is asserted. |
| Repudiation            | The database is a local cache of public advisories with no user actions to attribute.          |
| Information Disclosure | The database holds only public advisory data.                                                  |
| Denial of Service      | A damaged file makes the scan fail with an error; integrity of the file is covered by T03.T.   |
| Elevation of Privilege | The database is read and written with the rights of the invoking user.                         |

## ReportFiles

**Trust Boundary:** OperatorHost **Role:** Rendered reports (table, JSON, SARIF,
HTML, CRA), the `--badge` SVG and the CI files that `bomscan init` writes.
**Data Flows:** DF04 **Pod Co-location:** N/A

### STRIDE-A Analysis

#### Tier 1 — Direct Exposure (No Prerequisites)

*No Tier 1 threats identified.*

#### Tier 2 — Conditional Risk

*No Tier 2 threats identified.*

#### Tier 3 — Defense-in-Depth

| ID     | Category               | Threat                                                                                                                                                                    | Prerequisites       | Affected Flow | Mitigation                                                                      | Status    |
| ------ | ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- | ------------- | ------------------------------------------------------------------------------- | --------- |
| T04.T  | Tampering              | SBOM strings inject markup or script into the HTML or CRA report                                                                                                          | SbomFile Compromise | DF02, DF04    | Tera autoescaping for the `.html` templates; the templates use no `safe` filter | Mitigated |
| T04.T2 | Tampering              | `bomscan init` overwrites existing CI workflow or `bomscan.toml` files                                                                                                    | Host/OS Access      | DF04          | `init` refuses to overwrite an existing file unless `--force` is given          | Mitigated |
| T04.I  | Information Disclosure | Reports, SARIF files and CI artifacts contain the complete component inventory and the list of open vulnerabilities, readable by anyone with access to the artifact store | Host/OS Access      | DF04          | None in code; storage and retention are the operator's choice                   | Open      |

#### Categories Not Applicable

| Category               | Justification                                                             |
| ---------------------- | ------------------------------------------------------------------------- |
| Spoofing               | Report files carry no identity that the system relies on.                 |
| Repudiation            | Report generation involves no actor beyond the operator who runs the CLI. |
| Denial of Service      | Report size is bounded by the input limits of the parser.                 |
| Elevation of Privilege | Files are written with the rights of the invoking user.                   |
| Abuse                  | Reports are output only and expose no feature to misuse.                  |

## BomscanServer

**Trust Boundary:** ServerHost **Role:** The `bomscan-server` axum HTTP API on
`0.0.0.0:3000`: open registration, Bearer API key check, storage and retrieval
of scan reports. **Data Flows:** DF08, DF09, DF10 **Pod Co-location:** N/A

### STRIDE-A Analysis

#### Tier 1 — Direct Exposure (No Prerequisites)

| ID     | Category               | Threat                                                                                                                                                                                                                         | Prerequisites | Affected Flow | Mitigation                                                                                  | Status    |
| ------ | ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------- | ------------- | ------------------------------------------------------------------------------------------- | --------- |
| T05.S  | Spoofing               | Anyone registers accounts without email verification or rate limit, including with an email address that belongs to someone else, which blocks the real owner from registering                                                 | None          | DF09          | Only a check that the email is non-empty and contains `@`                                   | Open      |
| T05.T  | Tampering              | SQL injection through the email, the scan id or the report fields                                                                                                                                                              | None          | DF09, DF10    | All SQL uses `rusqlite::params!` placeholders                                               | Mitigated |
| T05.R  | Repudiation            | Registrations, uploads, reads and failed authentication attempts leave no record, so abuse cannot be traced                                                                                                                    | None          | DF08, DF09    | None: `tracing` logs only the startup line                                                  | Open      |
| T05.I  | Information Disclosure | `POST /api/v1/auth/register` answers `email already registered`, which lets anyone test whether an email address has an account                                                                                                | None          | DF09          | None                                                                                        | Open      |
| T05.I2 | Information Disclosure | Internal errors return the raw `rusqlite` or `serde_json` error text in the JSON body                                                                                                                                          | None          | DF09          | None: `ApiError::Internal(e.to_string())` is sent to the client                             | Open      |
| T05.D  | Denial of Service      | Mass registration grows `api_keys`, which has no index on `key_hash`; every request with any Bearer token runs that lookup while holding the single `Mutex<Connection>`, and the synchronous SQLite call blocks a Tokio worker | None          | DF09, DF10    | None                                                                                        | Open      |
| T05.D2 | Denial of Service      | Oversized request bodies or very large page sizes exhaust memory                                                                                                                                                               | None          | DF08, DF09    | axum `Json` default body limit of 2 MiB; `limit` clamped to 1..=100, `offset` to at least 0 | Mitigated |

#### Tier 2 — Conditional Risk

| ID     | Category               | Threat                                                                                                                                               | Prerequisites      | Affected Flow | Mitigation                                                                 | Status    |
| ------ | ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------ | ------------- | -------------------------------------------------------------------------- | --------- |
| T05.S2 | Spoofing               | An on-path attacker reads the API key from the `Authorization` header or from the registration response on the plain HTTP listener and replays it    | Internal Network   | DF08, DF09    | None: no TLS in the server and no option to enable it                      | Open      |
| T05.S3 | Spoofing               | A leaked API key stays valid without end, because no endpoint or code path writes `revoked_at` and no rotation exists                                | Authenticated User | DF08, DF09    | The lookup honors `revoked_at IS NULL`, but nothing sets it                | Open      |
| T05.I3 | Information Disclosure | On plain HTTP, uploaded and downloaded reports (component inventories and vulnerabilities) can be read in transit                                    | Internal Network   | DF08, DF09    | None                                                                       | Open      |
| T05.D3 | Denial of Service      | An account uploads an unlimited number of reports of up to 2 MiB each and fills the disk                                                             | Authenticated User | DF08, DF10    | None: no per-account quota                                                 | Open      |
| T05.E  | Elevation of Privilege | An authenticated user reads another account's scan by guessing or learning its id                                                                    | Authenticated User | DF09, DF10    | `get_by_id` and `list` filter on `account_id`; scan ids are random UUID v4 | Mitigated |
| T05.A  | Abuse                  | A client stores a fabricated report or counters; the server stores the `AnalysisReport` and its statistics exactly as sent, without recomputing them | Authenticated User | DF08          | None                                                                       | Open      |

#### Tier 3 — Defense-in-Depth

*No Tier 3 threats identified.*

#### Categories Not Applicable

| Category | Justification                                                              |
| -------- | -------------------------------------------------------------------------- |
| —        | All seven STRIDE-A categories have at least one threat for this component. |

## BomscanServerDB

**Trust Boundary:** ServerHost **Role:** SQLite file `bomscan-server.db` in the
server's working directory with the `accounts`, `api_keys` and `scans` tables.
**Data Flows:** DF10 **Pod Co-location:** N/A

### STRIDE-A Analysis

#### Tier 1 — Direct Exposure (No Prerequisites)

*No Tier 1 threats identified.*

#### Tier 2 — Conditional Risk

*No Tier 2 threats identified.*

#### Tier 3 — Defense-in-Depth

| ID     | Category               | Threat                                                                                                      | Prerequisites  | Affected Flow | Mitigation                                                                                   | Status    |
| ------ | ---------------------- | ----------------------------------------------------------------------------------------------------------- | -------------- | ------------- | -------------------------------------------------------------------------------------------- | --------- |
| T06.T  | Tampering              | A local user who can write the file inserts an `api_keys` row with a known hash, or edits stored reports    | Host/OS Access | DF10          | None: no integrity protection; file mode is left to SQLite and the process umask             | Open      |
| T06.I  | Information Disclosure | A local user or a backup reader obtains all email addresses and full reports, which are stored in plaintext | Host/OS Access | DF10          | None: no encryption at rest; file mode is left to SQLite and the process umask               | Open      |
| T06.I2 | Information Disclosure | A stolen database copy reveals usable API keys                                                              | Host/OS Access | DF10          | Only the SHA-256 hash and a 15-character prefix are stored; the 160-bit random secret is not | Mitigated |

#### Categories Not Applicable

| Category               | Justification                                                                     |
| ---------------------- | --------------------------------------------------------------------------------- |
| Spoofing               | The file is opened by path by the server process; no remote identity is involved. |
| Repudiation            | Attribution of actions is analyzed at the server (T05.R).                         |
| Denial of Service      | Growth of the file through uploads is analyzed at the server (T05.D3).            |
| Elevation of Privilege | The file grants no rights beyond those of the server process.                     |
| Abuse                  | The data store has no feature of its own to misuse.                               |

## ReleaseWorkflow

**Trust Boundary:** GitHubActions **Role:** `.github/workflows/release.yml`:
builds the `bomscan` binary for four targets on a `v*` tag, checks ELF hardening
and publishes the archives as a GitHub Release. **Data Flows:** DF11 **Pod
Co-location:** N/A

### STRIDE-A Analysis

#### Tier 1 — Direct Exposure (No Prerequisites)

*No Tier 1 threats identified.*

#### Tier 2 — Conditional Risk

| ID    | Category | Threat                                                                   | Prerequisites   | Affected Flow | Mitigation                                                  | Status   |
| ----- | -------- | ------------------------------------------------------------------------ | --------------- | ------------- | ----------------------------------------------------------- | -------- |
| T07.S | Spoofing | Someone without repository rights pushes a `v*` tag to publish a release | Privileged User | DF11          | GitHub allows tag pushes only to accounts with write access | Platform |

#### Tier 3 — Defense-in-Depth

| ID     | Category               | Threat                                                                                                                                                                                                                                                                              | Prerequisites              | Affected Flow | Mitigation                                                     | Status |
| ------ | ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------- | ------------- | -------------------------------------------------------------- | ------ |
| T07.T  | Tampering              | Release archives are published without checksums, signatures or provenance attestations, so users cannot verify that a downloaded archive is the one the workflow built                                                                                                             | ReleaseWorkflow Compromise | DF11          | None                                                           | Open   |
| T07.T2 | Tampering              | Third-party actions are referenced by mutable tags (`actions/checkout@v4`, `actions/upload-artifact@v4`, `actions/download-artifact@v4`, `Swatinem/rust-cache@v2`, `dtolnay/rust-toolchain@stable`, `softprops/action-gh-release@v2`); a moved tag runs foreign code in the release | GitHubAction Compromise    | DF11          | None: no commit-SHA pinning                                    | Open   |
| T07.E  | Elevation of Privilege | `permissions: contents: write` is set for the whole workflow, so every build job, including `cargo install cross --locked` without a version pin, runs with a token that can write releases                                                                                         | BuildDependency Compromise | DF11          | None: the write permission is not limited to the `release` job | Open   |

#### Categories Not Applicable

| Category               | Justification                                                                                      |
| ---------------------- | -------------------------------------------------------------------------------------------------- |
| Repudiation            | GitHub records every tag push and workflow run with the acting account.                            |
| Information Disclosure | The workflow uses no secrets other than the built-in `GITHUB_TOKEN` and builds public source code. |
| Denial of Service      | A failed release run affects only the release and is retried by pushing again.                     |
| Abuse                  | The workflow has no feature beyond building and publishing.                                        |

## OSVAPI

**Trust Boundary:** — (outside all boundaries) **Role:** OSV.dev query API
`https://api.osv.dev/v1/query`, the primary vulnerability source for scans and
for `db update`. **Data Flows:** DF05 **Pod Co-location:** N/A

### STRIDE-A Analysis

#### Tier 1 — Direct Exposure (No Prerequisites)

*No Tier 1 threats identified.*

#### Tier 2 — Conditional Risk

*No Tier 2 threats identified.*

#### Tier 3 — Defense-in-Depth

| ID    | Category               | Threat                                                                                                                                 | Prerequisites     | Affected Flow | Mitigation                                                                                                       | Status    |
| ----- | ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------- | ----------------- | ------------- | ---------------------------------------------------------------------------------------------------------------- | --------- |
| T08.S | Spoofing               | A network attacker impersonates `api.osv.dev` and returns forged answers                                                               | OSVAPI Compromise | DF05          | rustls with the *ring* provider and only the bundled Mozilla roots (`crates/bomscan-core/src/http.rs`)           | Mitigated |
| T08.T | Tampering              | A compromised or faulty OSV service omits or alters advisories, which produces false negatives                                         | OSVAPI Compromise | DF05          | None: answers are not cross-checked                                                                              | Open      |
| T08.I | Information Disclosure | Every PURL and version of the scanned SBOM is sent to OSV.dev, which reveals the product's component inventory to the service operator | OSVAPI Compromise | DF05          | None: inherent to online mode; `--offline` avoids it                                                             | Open      |
| T08.D | Denial of Service      | OSV is slow or unreachable and the scan stalls or reports nothing                                                                      | OSVAPI Compromise | DF05          | 10 s connect and 30 s request timeouts, at most 10 pages, failed lookups become scan gaps that force exit code 2 | Mitigated |

#### Categories Not Applicable

| Category               | Justification                                                              |
| ---------------------- | -------------------------------------------------------------------------- |
| Repudiation            | bomscan does not depend on attributing actions of the external service.    |
| Elevation of Privilege | The service receives no rights in bomscan; its answers are parsed as data. |
| Abuse                  | bomscan uses only the documented query API.                                |

## NVDAPI

**Trust Boundary:** — (outside all boundaries) **Role:** NVD CVE API 2.0
`https://services.nvd.nist.gov/rest/json/cves/2.0`, used for components without
an OSV-covered PURL and for every component with `--nvd`. **Data Flows:** DF06
**Pod Co-location:** N/A

### STRIDE-A Analysis

#### Tier 1 — Direct Exposure (No Prerequisites)

*No Tier 1 threats identified.*

#### Tier 2 — Conditional Risk

*No Tier 2 threats identified.*

#### Tier 3 — Defense-in-Depth

| ID    | Category               | Threat                                                                                                   | Prerequisites     | Affected Flow | Mitigation                                                                                                          | Status    |
| ----- | ---------------------- | -------------------------------------------------------------------------------------------------------- | ----------------- | ------------- | ------------------------------------------------------------------------------------------------------------------- | --------- |
| T09.S | Spoofing               | A network attacker impersonates the NVD host and collects the `apiKey` header or returns forged CVE data | NVDAPI Compromise | DF06          | rustls with bundled Mozilla roots; the `apiKey` header value is marked sensitive                                    | Mitigated |
| T09.T | Tampering              | Wrong or incomplete NVD data produces false negatives or false positives                                 | NVDAPI Compromise | DF06          | None: answers are not cross-checked                                                                                 | Open      |
| T09.I | Information Disclosure | CPE strings and keyword queries derived from the SBOM reveal the component inventory to the NVD operator | NVDAPI Compromise | DF06          | None: inherent to online mode; `--offline` avoids it                                                                | Open      |
| T09.D | Denial of Service      | NVD rate limits (HTTP 429/403) or outages stall the scan                                                 | NVDAPI Compromise | DF06          | 10 s connect and 60 s request timeouts, at most 5 pages, 3 attempts for retryable errors, failures become scan gaps | Mitigated |

#### Categories Not Applicable

| Category               | Justification                                                              |
| ---------------------- | -------------------------------------------------------------------------- |
| Repudiation            | bomscan does not depend on attributing actions of the external service.    |
| Elevation of Privilege | The service receives no rights in bomscan; its answers are parsed as data. |
| Abuse                  | bomscan uses only the documented query API.                                |

## CISAKEV

**Trust Boundary:** — (outside all boundaries) **Role:** CISA Known Exploited
Vulnerabilities JSON feed on `www.cisa.gov`, used to flag findings as known
exploited. **Data Flows:** DF07 **Pod Co-location:** N/A

### STRIDE-A Analysis

#### Tier 1 — Direct Exposure (No Prerequisites)

*No Tier 1 threats identified.*

#### Tier 2 — Conditional Risk

*No Tier 2 threats identified.*

#### Tier 3 — Defense-in-Depth

| ID    | Category          | Threat                                                                                   | Prerequisites      | Affected Flow | Mitigation                                                                                           | Status    |
| ----- | ----------------- | ---------------------------------------------------------------------------------------- | ------------------ | ------------- | ---------------------------------------------------------------------------------------------------- | --------- |
| T10.S | Spoofing          | A network attacker impersonates `www.cisa.gov` and serves a forged catalogue             | CISAKEV Compromise | DF07          | rustls with bundled Mozilla roots                                                                    | Mitigated |
| T10.T | Tampering         | A wrong catalogue removes or adds KEV flags and due dates, which changes triage priority | CISAKEV Compromise | DF07          | None: the catalogue is not cross-checked                                                             | Open      |
| T10.D | Denial of Service | The catalogue download fails and KEV flags are silently missing                          | CISAKEV Compromise | DF07          | 10 s connect and 30 s request timeouts; a failed download becomes a scan gap when there are findings | Mitigated |

#### Categories Not Applicable

| Category               | Justification                                                                       |
| ---------------------- | ----------------------------------------------------------------------------------- |
| Repudiation            | bomscan does not depend on attributing actions of the external service.             |
| Information Disclosure | The CLI downloads the whole catalogue with a plain GET and sends no component data. |
| Elevation of Privilege | The service receives no rights in bomscan; its answers are parsed as data.          |
| Abuse                  | bomscan uses only the public catalogue download.                                    |

## References

### Methodology

- [STRIDE threat categories](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-threats)
- [Microsoft Threat Modeling Tool](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool)
- [Traffic Light Protocol 2.0 (FIRST)](https://www.first.org/tlp/)

### Specifications and External Services

- [CycloneDX specification overview](https://cyclonedx.org/specification/overview/)
- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)
- [OSV API](https://google.github.io/osv.dev/api/)
- [NVD CVE API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [GitHub Actions security hardening](https://docs.github.com/en/actions/security-guides/security-hardening-for-github-actions)

### Libraries

- [axum 0.8](https://docs.rs/axum/0.8/axum/)
- [tokio](https://docs.rs/tokio/)
- [serde_json](https://docs.rs/serde_json/)
- [Tera template engine](https://keats.github.io/tera/)
- [rusqlite](https://docs.rs/rusqlite/)
- [SQLite documentation](https://www.sqlite.org/docs.html)
- [rustls](https://docs.rs/rustls/)
- [ring](https://docs.rs/ring/)
- [uuid](https://docs.rs/uuid/)

### Internal Documents

- [Assessment summary](0-assessment.md)
- [Architecture overview](0.1-architecture.md)
- [Threat model](1-threatmodel.md)
- [Security findings](3-findings.md)
- [Threat inventory](threat-inventory.json)
- [STRIDE overview of bomscan](../stride.md)
- [Microsoft Threat Modeling Tool model](../bomscan.tm7)

### Source Files

- [Outbound HTTP client](../../../crates/bomscan-core/src/http.rs)
- [Terminal output filtering](../../../crates/bomscan-core/src/report/mod.rs)
- [Release workflow](../../../.github/workflows/release.yml)

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.
