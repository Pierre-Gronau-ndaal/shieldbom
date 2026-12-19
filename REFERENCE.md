# Reference

Authoritative, descriptive reference for bomscan 0.3.9: the `bomscan`
command-line interface and the `bomscan-server` HTTP API. For installation and
examples see [README.md](README.md); for the repository layout see
[structure.md](structure.md).

The source of truth is the code. The CLI arguments are defined in
`crates/bomscan-cli/src/cli.rs`; the HTTP routes in
`crates/bomscan-server/src/routes/`.

## Synopsis

```text
bomscan <COMMAND> [OPTIONS]
bomscan --check-update
bomscan --self-update [--no-self-update]
bomscan --help | -h
bomscan --version | -V
bomscan-server
```

## `bomscan` update options

These options come before any command. `--check-update` and `--self-update` are
terminal: they act, print one line and exit, and a command given with them does
not run. They cannot be used together (exit code 2).

| Option             | Environment              | Description                                                                                        |
| ------------------ | ------------------------ | -------------------------------------------------------------------------------------------------- |
| `--check-update`   |                          | Report whether a newer stable release exists on GitLab, then exit.                                 |
| `--self-update`    |                          | Download the binary for the running target, verify its SHA-256, replace the executable, then exit. |
| `--no-self-update` | `BOMSCAN_NO_SELF_UPDATE` | Policy opt-out: refuse `--self-update`. `1`, `true`, `yes`, `on` (any case) are true.              |

| Exit code | Meaning                                                                               |
| --------- | ------------------------------------------------------------------------------------- |
| 0         | Up to date, update installed, or update host unreachable (nothing was changed).       |
| 1         | `--self-update` failed: no asset for this target, checksum mismatch or install error. |
| 3         | `--self-update` refused by `--no-self-update` or `BOMSCAN_NO_SELF_UPDATE`.            |
| 10        | `--check-update`: a newer release is available.                                       |

Only stable releases are offered; pre-releases are skipped, and the newest
version is the semantic-version maximum, not the first release listed. The
download must match the line for its exact file name in
`bomscan-<version>-SHA256SUMS.txt` of the same release. That is an integrity
check, not a signature.

## `bomscan` commands

| Command              | Description                                                             |
| -------------------- | ----------------------------------------------------------------------- |
| `scan <FILE>`        | Scan an SBOM file for vulnerabilities and licence issues.               |
| `validate <FILE>`    | Parse an SBOM file and report its format and component count.           |
| `db update`          | Download or update the local vulnerability database.                    |
| `db info`            | Show the local database location, size, source, age and record counts.  |
| `db export <OUTPUT>` | Copy the local database to a file, for transfer to air-gapped systems.  |
| `db import <FILE>`   | Validate a database file and install it as the local database.          |
| `init`               | Write a CI configuration and `bomscan.toml` into the current directory. |
| `version`            | Print `bomscan <version>` to stdout.                                    |
| `help [COMMAND]`     | Print help for the program or a command.                                |

Every command accepts `-h`/`--help`. The top-level command also accepts
`-V`/`--version`.

### `scan`

- **Description:** parses the SBOM, looks up vulnerabilities, checks licences,
  writes a report to stdout and sets the exit code.
- **Usage:** `bomscan scan <FILE> [OPTIONS]`
- **Arguments:** `FILE`: path: the SBOM file (SPDX or CycloneDX, see
  [Input formats](#input-formats)).

Options:

| Option               | Value                                       | Default                     | Description                                                                                                                                   |
| -------------------- | ------------------------------------------- | --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `-f`, `--format`     | `table`, `json`, `sarif`, `html`, `cra`     | `table`                     | Output format, see [Output formats](#output-formats).                                                                                         |
| `--severity`         | `critical`, `high`, `medium`, `low`, `none` | `medium`                    | Lowest severity that sets exit code 1.                                                                                                        |
| `--offline`          | flag                                        | off                         | Use the local database only. No OSV.dev, NVD or CISA KEV request is made.                                                                     |
| `--nvd`              | flag                                        | off                         | Also query NVD API 2.0 for components that are sent to OSV.dev. Components that OSV.dev does not cover are sent to NVD with or without it.    |
| `--db`               | path                                        | `$HOME/.bomscan/vuln.db`    | The local database file that an offline scan reads. Requires `--offline`; without it, exit code 2. The 30-day age check applies to this file. |
| `--allow-stale`      | flag                                        | off                         | With `--offline`: scan with a database that is 30 days old or older.                                                                          |
| `--sync`             | flag                                        | off                         | After the scan, upload the report to a bomscan server with `POST /api/v1/scans`. Requires an API key.                                         |
| `--api-key`          | string                                      | `BOMSCAN_API_KEY`           | API key for `--sync`, sent as `Authorization: Bearer <key>`.                                                                                  |
| `--server`           | URL                                         | `https://api.shieldbom.com` | Server for `--sync`. Environment: `BOMSCAN_SERVER_URL`. A trailing `/` is removed.                                                            |
| `--badge`            | path                                        | none                        | Write an SVG badge to this path after the scan and print a README snippet to stderr.                                                          |
| `--product-name`     | string                                      | none                        | CRA report: product name.                                                                                                                     |
| `--product-version`  | string                                      | none                        | CRA report: product version.                                                                                                                  |
| `--manufacturer`     | string                                      | none                        | CRA report: manufacturer name.                                                                                                                |
| `--support-period`   | string                                      | none                        | CRA report: security support period, for example `5 years from 2026-01-01`.                                                                   |
| `--update-mechanism` | string                                      | none                        | CRA report: how security updates are delivered.                                                                                               |

Behaviour that depends on the options:

- `--sync` without an API key stops the command with exit code 1 before the scan
  starts.
- With `--offline`, a local database that is 7 to 29 days old gives a warning on
  stderr. A database that is 30 days old or older stops the scan with exit code
  2, unless `--allow-stale` is given. Without a local database there is no age
  check.
- With `--format cra`, a missing `--product-name`, `--product-version` or
  `--manufacturer` gives a warning on stderr. The report then contains
  placeholders and a `DRAFT — NOT FOR COMPLIANCE USE` banner.
- Without `--offline`, PURLs of ecosystems that OSV.dev answers are sent to
  OSV.dev. All other components, including components without a PURL, are sent
  to NVD. Every finding is then checked against the CISA KEV catalogue.
- Progress, warnings, notes and the disclaimer go to stderr. The report goes to
  stdout.

### `validate`

- **Description:** parses the SBOM file and prints
  `Valid <format> with <n> components` to stdout.
- **Usage:** `bomscan validate <FILE>`
- **Arguments:** `FILE`: path: the SBOM file.
- **Exit codes:** 0 the file was parsed; 2 the file could not be read, detected
  or parsed (`Validation failed: <reason>` on stderr).

### `db update`

- **Description:** queries OSV.dev (`https://api.osv.dev/v1/query`) for a
  built-in list of 16 seed packages and stores the results in
  `$HOME/.bomscan/vuln.db`. Each package is fetched to its last result page, at
  most 10 pages; the HTTP timeout per request is 30 seconds. All results are
  written in one transaction, so a scan that reads the database at the same time
  sees the old or the new state. Advisories read before a failure are kept.
  `last_updated` is set only when every package was fetched completely; after an
  incomplete update it keeps its earlier value, so the 30-day check of
  `scan --offline` still applies. Every failed package is listed on stderr.
- **Usage:** `bomscan db update`
- **Exit codes:** 0 every package was fetched completely; 1 the database could
  not be opened or written; 2 at least one package could not be fetched
  completely (`UPDATE INCOMPLETE` on stderr).

### `db info`

- **Description:** prints to stdout the location, file size, schema version,
  source, last complete update, last attempt with its result, the seed packages
  fetched completely in the last attempt (and why the others failed), total
  records, unique vulnerabilities and unique packages of the local database. If
  the database does not exist, it prints the expected location and the hint to
  run `bomscan db update`.
- **Usage:** `bomscan db info`
- **Exit codes:** 0 done; 1 the database could not be opened.

### `db export`

- **Description:** copies `$HOME/.bomscan/vuln.db` to `OUTPUT` and prints the
  output path, CVE records, unique CVEs, last update and file size to stderr.
- **Usage:** `bomscan db export <OUTPUT>`
- **Arguments:** `OUTPUT`: path: the file to write.
- **Exit codes:** 0 done; 1 no local database exists, or the copy failed.

### `db import`

- **Description:** checks that `FILE` is an SQLite database with the
  `vulnerabilities` and `metadata` tables and a schema version this bomscan can
  read, then copies it to `$HOME/.bomscan/vuln.db`, replacing the existing
  database. Prints the same statistics as `db export` to stderr.
- **Usage:** `bomscan db import <FILE>`
- **Arguments:** `FILE`: path: the database file to import.
- **Exit codes:** 0 done; 1 the file does not exist, is not a bomscan database,
  or the copy failed.

### `init`

- **Description:** writes, relative to the current directory, a CI configuration
  and `bomscan.toml`. Existing files are not overwritten without `--force`.
- **Usage:** `bomscan init [OPTIONS]`

| Option        | Value                      | Default  | Description                               |
| ------------- | -------------------------- | -------- | ----------------------------------------- |
| `--ci`        | `github`, `gitlab`, `none` | `github` | CI platform to write a configuration for. |
| `--force`     | flag                       | off      | Overwrite existing files.                 |
| `-y`, `--yes` | flag                       | off      | Accepted, but not read in this version.   |

Files written:

| `--ci`   | Files                                           |
| -------- | ----------------------------------------------- |
| `github` | `.github/workflows/bomscan.yml`, `bomscan.toml` |
| `gitlab` | `gitlab-bomscan.yml`, `bomscan.toml`            |
| `none`   | `bomscan.toml`                                  |

- **Exit codes:** 0 done; 1 a file exists and `--force` was not given
  (`<path> already exists. Use --force to overwrite.`), or a file could not be
  written.

### `version`

- **Description:** prints `bomscan <version>` to stdout.
- **Usage:** `bomscan version`
- **Exit codes:** 0.

## Exit codes

| Code | Meaning                                                                                                                                                                                                                                                                                                       |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0    | Success. For `scan`: the scan is complete, no finding has the `--severity` level or higher, and there is no licence issue. Also for `--help` and `--version`.                                                                                                                                                 |
| 1    | For `scan`: a finding with the `--severity` level or higher, or at least one licence issue. For every command: an error that ends the command (`Error: <message>` on stderr), for example a failed network connection to the OSV.dev or NVD API, a failed `--sync` upload, or a file that cannot be written.  |
| 2    | For `scan`: the scan is incomplete (at least one lookup failed or was not possible; this takes precedence over 1), the SBOM cannot be read or parsed, the SBOM has no components, or the offline database is too old. For `validate`: the SBOM cannot be read or parsed. Also invalid command-line arguments. |

The `--help` text of `bomscan` lists 2 for network errors. In the code, a failed
lookup that is recorded as a scan gap gives 2; a network error that ends the
command gives 1.

Severity order for `--severity`, from lowest to highest: `none`, `low`,
`medium`, `high`, `critical`. A finding with unknown severity counts as higher
than `critical`, so it always sets exit code 1. Licence issues set exit code 1
at every `--severity` level.

## Environment variables

| Variable              | Used by                     | Description                                                                                                                                                           |
| --------------------- | --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `BOMSCAN_API_KEY`     | `scan --sync`               | Default for `--api-key`.                                                                                                                                              |
| `BOMSCAN_SERVER_URL`  | `scan --sync`               | Default for `--server`.                                                                                                                                               |
| `BOMSCAN_NVD_API_KEY` | `scan`                      | NVD API key, sent as the `apiKey` header. With a key, NVD requests are 650 ms apart; without one, 6500 ms. An empty or invalid value gives a warning and is not sent. |
| `HOME`                | `scan --offline`, `db`      | The local database is `$HOME/.bomscan/vuln.db`. If `HOME` is not set, the `db` commands fail.                                                                         |
| `RUST_LOG`            | `bomscan`, `bomscan-server` | Log filter for `tracing` (for example `info`, `debug`). Logs go to stdout.                                                                                            |

## Configuration files

`bomscan init` writes `bomscan.toml` with the keys `scan.sbom_file`,
`scan.severity` and `output.format`. `bomscan` does not read this file in this
version; all settings come from options and environment variables.

## Input formats

| Format                 | Detected by file name      | Detected by content                                |
| ---------------------- | -------------------------- | -------------------------------------------------- |
| SPDX 2.3 JSON          | `*.spdx.json`              | JSON object with `spdxVersion`                     |
| SPDX 2.3 tag-value     | `*.spdx`, `*.spdx.tv`      | Text that starts with `SPDXVersion:`               |
| CycloneDX 1.4–1.7 JSON | `*.cdx.json`, `*.bom.json` | JSON object with `bomFormat`                       |
| CycloneDX 1.4–1.7 XML  | `*.cdx.xml`, `*.bom.xml`   | Text that starts with `<` and contains `cyclonedx` |

The file name is checked first. For CycloneDX, the version shown in reports is
read from `specVersion` (JSON) or from the namespace
`http://cyclonedx.org/schema/bom/1.x` (XML).

Limits:

- File size: at most 50 MiB (52,428,800 bytes).
- Components: at most 100,000.

## Output formats

| `--format` | Content on stdout                                                                                    |
| ---------- | ---------------------------------------------------------------------------------------------------- |
| `table`    | Human-readable terminal table with summary, findings and licence issues. The disclaimer is included. |
| `json`     | The analysis report as pretty-printed JSON (see below).                                              |
| `sarif`    | SARIF 2.1.0.                                                                                         |
| `html`     | A self-contained HTML report.                                                                        |
| `cra`      | An HTML report of EU Cyber Resilience Act indicators derived from the SBOM.                          |

For every format except `table`, the disclaimer is also printed to stderr.

Top-level fields of the JSON report:

| Field             | Type             | Description                                                                                                                               |
| ----------------- | ---------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `sbom_file`       | string           | Path of the scanned file.                                                                                                                 |
| `format_detected` | string           | Detected format, for example `Spdx23Json`, `CycloneDx17Json`, `CycloneDx16Xml`.                                                           |
| `components`      | array            | Parsed components.                                                                                                                        |
| `vulnerabilities` | array            | Findings (see below).                                                                                                                     |
| `license_issues`  | array            | Licence issues.                                                                                                                           |
| `stats`           | object           | Counts: `total_components`, `components_with_vulns`, `total_vulns`, `critical`, `high`, `medium`, `low`, `unconfirmed`, `license_issues`. |
| `timestamp`       | string           | Time of the scan (UTC, RFC 3339).                                                                                                         |
| `disclaimer`      | string           | Disclaimer text.                                                                                                                          |
| `scan_gaps`       | array            | Failed or impossible lookups: `component_name`, `component_version`, `source`, `reason`. Not empty means the scan is incomplete.          |
| `offline`         | boolean          | `true` for an `--offline` scan.                                                                                                           |
| `unverified`      | array of strings | Debian/Ubuntu components without source package information and without findings.                                                         |

Fields of a finding in `vulnerabilities`: `component_name`, `component_version`,
`cve_id`, `severity` (`None`, `Low`, `Medium`, `High`, `Critical`, `Unknown`),
`cvss_score`, `source`, `affected_versions` (`display`, `ranges[].introduced`,
`ranges[].fixed`), `fixed_version`, `description`, `in_kev`, `kev_due_date`,
`unconfirmed`.

## `bomscan-server`

### Server configuration

`bomscan-server` takes no command-line options.

| Setting        | Value                                                                        |
| -------------- | ---------------------------------------------------------------------------- |
| Listen address | `0.0.0.0:3000`, plain HTTP (no TLS)                                          |
| Database       | SQLite file `bomscan-server.db` in the working directory, created if missing |
| Request body   | At most 2 MiB (axum default); a larger body gives 413                        |
| Logging        | `RUST_LOG`                                                                   |

### Routes

| Method | Path                    | Authentication | Description                                             |
| ------ | ----------------------- | -------------- | ------------------------------------------------------- |
| `GET`  | `/health`               | none           | Liveness check. Returns `200` and `ok` as `text/plain`. |
| `POST` | `/api/v1/auth/register` | none           | Create an account and its API key.                      |
| `POST` | `/api/v1/scans`         | API key        | Store a scan report.                                    |
| `GET`  | `/api/v1/scans`         | API key        | List the account's scans, newest first.                 |
| `GET`  | `/api/v1/scans/{id}`    | API key        | Return one scan with its full report.                   |

`GET` routes also answer `HEAD`. A known path with another method gives `405`
with an `Allow` header and an empty body.

### Authentication

Protected routes need the header `Authorization: Bearer <api_key>`. The key has
the form `sk_live_` followed by 40 hexadecimal characters. The server stores
only its SHA-256 hash. A key with a revocation time is refused.

| Condition                           | Status | `error`                        |
| ----------------------------------- | ------ | ------------------------------ |
| No `Authorization` header           | 401    | `missing Authorization header` |
| Header does not start with `Bearer` | 401    | `invalid Authorization format` |
| Unknown or revoked key              | 401    | `invalid or revoked API key`   |

A path that matches no route gives `401` without a valid key, and `404` with an
empty body with a valid key.

### `POST /api/v1/auth/register`

Request body (`Content-Type: application/json`):

| Field   | Type   | Required | Rule              |
| ------- | ------ | -------- | ----------------- |
| `email` | string | yes      | Must contain `@`. |

Response `200`, `application/json`:

| Field        | Type   | Description                                        |
| ------------ | ------ | -------------------------------------------------- |
| `account_id` | string | `acc_` followed by a UUID.                         |
| `email`      | string | The registered address.                            |
| `api_key`    | string | The API key. It is returned only in this response. |
| `key_prefix` | string | The first 15 characters of the key.                |
| `plan`       | string | Always `free`.                                     |

Errors:

| Status | Cause                                    | Body                                   |
| ------ | ---------------------------------------- | -------------------------------------- |
| 400    | Empty `email` or no `@`                  | `{"error":"invalid email"}`            |
| 400    | Address already registered               | `{"error":"email already registered"}` |
| 400    | Body is not valid JSON                   | plain text                             |
| 413    | Body larger than 2 MiB                   | plain text                             |
| 415    | `Content-Type` is not `application/json` | plain text                             |
| 422    | JSON without a string `email`            | plain text                             |
| 500    | Database error                           | `{"error":"<message>"}`                |

### `POST /api/v1/scans`

Request body: an analysis report as written by `bomscan scan --format json` (see
[Output formats](#output-formats)). `bomscan scan --sync` sends this request.

Response `200`, `application/json`, a scan summary:

| Field              | Type    | Description                                                     |
| ------------------ | ------- | --------------------------------------------------------------- |
| `id`               | string  | UUID of the stored scan.                                        |
| `sbom_filename`    | string  | `sbom_file` of the report.                                      |
| `format_detected`  | string  | Display name of the format, for example `CycloneDX 1.7 (JSON)`. |
| `total_components` | integer | From `stats`.                                                   |
| `total_vulns`      | integer | From `stats`.                                                   |
| `critical_count`   | integer | From `stats.critical`.                                          |
| `high_count`       | integer | From `stats.high`.                                              |
| `medium_count`     | integer | From `stats.medium`.                                            |
| `low_count`        | integer | From `stats.low`.                                               |
| `license_issues`   | integer | From `stats.license_issues`.                                    |
| `created_at`       | string  | Time of storage (UTC, RFC 3339).                                |

Errors: `401` (see [Authentication](#authentication)); `400`, `413`, `415` and
`422` as plain text, as for `register`, where `422` means valid JSON that is not
an analysis report; `500` for a database error.

### `GET /api/v1/scans`

Returns a JSON array of scan summaries (same fields as the `POST` response) of
the authenticated account, ordered by `created_at`, newest first.

Query parameters:

| Parameter | Type    | Default | Rule                                                                                                       |
| --------- | ------- | ------- | ---------------------------------------------------------------------------------------------------------- |
| `limit`   | integer | 20      | Clamped to `1..=100`. A value below 1, including a negative one, becomes 1; a value above 100 becomes 100. |
| `offset`  | integer | 0       | A negative value becomes 0. An offset past the end gives `[]`.                                             |

Errors: `400` as plain text when a parameter is not an integer; `401`; `500`.

### `GET /api/v1/scans/{id}`

Returns one scan of the authenticated account: the summary fields of the `POST`
response and a `report` field with the stored analysis report.

Errors:

| Status | Cause                                                          | Body                              |
| ------ | -------------------------------------------------------------- | --------------------------------- |
| 401    | See [Authentication](#authentication)                          | `{"error":"..."}`                 |
| 404    | No scan with this `id`, or the scan belongs to another account | `{"error":"scan <id> not found"}` |
| 500    | Database error or stored report cannot be read                 | `{"error":"<message>"}`           |

### Error body

Errors raised by the handlers and the authentication layer have the content type
`application/json` and this shape:

```json
{"error": "<message>"}
```

| Status | Used for                                       |
| ------ | ---------------------------------------------- |
| 400    | Invalid input detected by a handler            |
| 401    | Missing, malformed, unknown or revoked API key |
| 404    | Scan not found                                 |
| 500    | Database or internal error                     |

Errors raised before a handler runs (invalid JSON, wrong content type, body too
large, invalid query string) are plain text (`text/plain; charset=utf-8`). `405`
and an unknown route with a valid key have an empty body.
