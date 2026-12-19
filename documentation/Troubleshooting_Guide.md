# bomscan troubleshooting guide

This guide helps you find and correct failures of bomscan 0.3.9: the `bomscan`
command line tool and the `bomscan-server` HTTP API. Each entry gives the
symptom (the message that you see), the root cause and the remedy. The messages
are copied from the source code.

For failures of the host (CPU, memory, disk, network, systemd, kernel), refer to
the sections at the end of this guide.

## How to use this guide

1. Find the exit code of the command (see [Exit codes](#exit-codes)).
2. Find the message on standard error.
3. Search this guide for the start of the message.
4. Do the steps in the remedy.
5. Run the command again and make sure that the message does not occur.

## Exit codes

`bomscan scan` uses these exit codes:

| Code | Meaning                                                                                                            |
| ---- | ------------------------------------------------------------------------------------------------------------------ |
| 0    | The scan is complete. No vulnerability at or above the `--severity` threshold and no license issue.                |
| 1    | The scan is complete and found vulnerabilities at or above the threshold, or license issues. Also: see the notice. |
| 2    | The input is not valid, the offline database is too old, or the scan is incomplete (one or more lookups failed).   |

> **NOTICE:** Exit code 1 has two meanings. The `--help` text says that errors
> give exit code 2. This is only true for input errors, a stale offline database
> and scan gaps. Other errors stop the program with exit code 1, the same code
> as "findings above the threshold". Examples are `--sync` without an API key, a
> failed upload and a missing offline database. In a CI pipeline, read standard
> error before you decide that code 1 means findings.

These errors give exit code 1 and start with `Error:`:

- Errors of `bomscan db update`, `db export` and `db import`.
- A missing offline database during `bomscan scan --offline`.
- All errors of `--sync`.
- Errors of `bomscan init`.
- A standard output that closes before the report is written, for example in
  `bomscan scan ... | head`: `Error: Broken pipe (os error 32)`.

`bomscan validate` gives exit code 2 and the message `Validation failed:` if the
file is not a valid SBOM.

## Collect diagnostic data

Do these steps before you report a problem.

1. Record the version:

   ```bash
   bomscan version
   ```

2. Record the state of the offline database:

   ```bash
   bomscan db info
   ```

3. Validate the SBOM file without a vulnerability lookup:

   ```bash
   bomscan validate sbom.cdx.json
   ```

4. Run the scan again with debug logs. The log filter is the `RUST_LOG`
   environment variable:

   ```bash
   RUST_LOG=debug bomscan scan sbom.cdx.json
   ```

   The log lines go to standard output, together with the report. Use the
   default table format when you collect logs. Do not use the logs as a JSON
   report.

5. Record the exit code:

   ```bash
   echo "$?"
   ```

## Input file failures

`bomscan scan` and `bomscan validate` read the SBOM file with the same parser.
The errors in this section give exit code 2.

### The file cannot be read

**Symptom:** `Error: Failed to read metadata: <path>: No such file or directory`
or `Error: Failed to read file: <path>: ...`.

**Cause:** The path is incorrect, the file is not readable by the user, or the
file is not valid UTF-8 text.

**Remedy:**

1. Make sure that the path is correct.

2. Make sure that the user can read the file:

   ```bash
   ls -l sbom.cdx.json
   ```

3. Make sure that the file is UTF-8 text:

   ```bash
   file sbom.cdx.json
   ```

### The file is larger than 50 MiB

**Symptom:** `Error: Input file too large: <n> bytes (max 50 MB)`.

**Cause:** bomscan does not read files larger than 50 MiB (52,428,800 bytes).
This limit protects the process from memory exhaustion.

**Remedy:**

1. Make sure that the file is an SBOM and not an archive or a log.
2. Split the SBOM into smaller SBOMs, for example one SBOM for each image or
   each sub-project.
3. Scan each smaller SBOM.

### The SBOM has more than 100,000 components

**Symptom:** `Error: Too many components: <n> (max 100,000)`.

**Cause:** bomscan does not accept an SBOM with more than 100,000 components.

**Remedy:** Split the SBOM into smaller SBOMs. Scan each smaller SBOM.

### bomscan cannot find the format

**Symptom:**
`Error: Unsupported SBOM format: Could not detect format for: <path>`.

**Cause:** bomscan finds the format first from the file name, then from the
content:

| File name ends with      | Format         |
| ------------------------ | -------------- |
| `.spdx.json`             | SPDX JSON      |
| `.spdx`, `.spdx.tv`      | SPDX tag-value |
| `.cdx.json`, `.bom.json` | CycloneDX JSON |
| `.cdx.xml`, `.bom.xml`   | CycloneDX XML  |

| Content                                                        | Format         |
| -------------------------------------------------------------- | -------------- |
| JSON object with the key `spdxVersion`                         | SPDX JSON      |
| JSON object with the key `bomFormat`                           | CycloneDX JSON |
| Text that starts with `SPDXVersion:`                           | SPDX tag-value |
| Text that starts with `<` and contains `cyclonedx` (lowercase) | CycloneDX XML  |

If no rule applies, the format is not known.

**Remedy:**

1. Rename the file with one of the extensions in the first table.
2. If you cannot rename the file, make sure that the content agrees with one of
   the rules in the second table.
3. Make sure that the file is SPDX 2.3 or CycloneDX 1.4 to 1.7. bomscan does not
   read other formats.

### The parser rejects the content

**Symptom:** One of these messages:

- `Error: Failed to parse SBOM: SPDX JSON: <detail>`
- `Error: Failed to parse SBOM: CycloneDX JSON: <detail>`
- `Error: Failed to parse SBOM: CycloneDX XML: <detail>`

**Cause:** The file name or the content selected a parser, but the content is
not valid for that format. A frequent cause is an incorrect extension, for
example XML content in a file that has the name `sbom.cdx.json`.

**Remedy:**

1. Read `<detail>`. It gives the line, the column or the field that is not
   correct.
2. Make sure that the extension agrees with the content.
3. Make the SBOM again with your SBOM generator.
4. Run `bomscan validate <file>` to make sure that the file is correct.

### The XML file contains a DOCTYPE or ENTITY declaration

**Symptom:**

```text
Error: Failed to parse SBOM: XML DOCTYPE/ENTITY declarations are not allowed for security reasons
```

**Cause:** The CycloneDX XML file contains the text `<!DOCTYPE` or `<!ENTITY`
(upper case or lower case, at any position, also in a comment). bomscan rejects
these declarations to prevent XML external entity (XXE) and entity expansion
attacks.

**Remedy:**

1. Find the declaration:

   ```bash
   grep -n -i -e '<!DOCTYPE' -e '<!ENTITY' sbom.cdx.xml
   ```

2. Make sure that the file comes from a source that you trust.

3. Make the SBOM again without a document type declaration, or use CycloneDX
   JSON.

> **NOTICE:** Do not remove the declaration from an SBOM that you do not trust.
> An unexpected entity declaration can be an attack. Find out where the file
> came from first.

### The SBOM contains no components

**Symptom:**
`Warning: No components found in SBOM file. The file may be malformed or empty.`
The exit code is 2.

**Cause:** The parser read the file without an error, but found no component.
Examples: a CycloneDX file without a `components` array, or an SPDX file without
packages. bomscan does not do a vulnerability lookup for an empty SBOM.

**Remedy:**

1. Make sure that the SBOM generator found the dependencies of the project.
2. Make sure that the components are in the top-level `components` array
   (CycloneDX) or in `packages` (SPDX).
3. Make the SBOM again.

## Vulnerability lookup failures

An online scan sends queries to these services:

| Service  | Used for                                                                                                |
| -------- | ------------------------------------------------------------------------------------------------------- |
| OSV.dev  | Components with a package URL (PURL) of a type that OSV.dev covers                                      |
| NVD      | Components without a PURL, with a PURL type that OSV.dev does not cover, or all components with `--nvd` |
| CISA KEV | The catalogue of known exploited vulnerabilities, for the findings                                      |

A failed query does not stop the scan. bomscan records it as a scan gap.

### The scan is incomplete (exit code 2)

**Symptom:**

```text
Warning: SCAN INCOMPLETE - <n> vulnerability lookup(s) failed or were not possible. The result is NOT evidence of absence of vulnerabilities (exit code 2).
  - <component> @ <version> [<source>]: <reason>
```

bomscan shows the first 10 gaps and then `... and <n> more`.

**Cause:** One or more lookups did not give a result. The report is not
complete. bomscan gives exit code 2 also when there are findings, because the
result cannot be trusted.

**Remedy:** Find the `<reason>` in this table and do the related remedy.

| Reason                                                                 | Remedy                                                                                   |
| ---------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `no version in SBOM; not queried`                                      | Add the version of the component to the SBOM.                                            |
| `not queried: OSV.dev unreachable or not responding`                   | See [OSV.dev or NVD cannot be reached](#osvdev-or-nvd-cannot-be-reached).                |
| `not queried: NVD unreachable or not responding`                       | See [OSV.dev or NVD cannot be reached](#osvdev-or-nvd-cannot-be-reached).                |
| `request timed out`, `could not connect`, `request failed`             | See [OSV.dev or NVD cannot be reached](#osvdev-or-nvd-cannot-be-reached).                |
| `unreadable response`                                                  | Run the scan again later. The service sent a response that bomscan cannot read.          |
| `HTTP <code>` (other status)                                           | Run the scan again later. The service sent an error status.                              |
| `rate limited (HTTP 429); set BOMSCAN_NVD_API_KEY or retry later`      | See [NVD is slow or limits the rate](#nvd-is-slow-or-limits-the-rate).                   |
| `HTTP 403; check BOMSCAN_NVD_API_KEY or retry later`                   | See [NVD is slow or limits the rate](#nvd-is-slow-or-limits-the-rate).                   |
| `results truncated ...`                                                | See [The results are truncated](#the-results-are-truncated).                             |
| `catalogue unavailable; known-exploited status not checked` (CISA KEV) | See [The CISA KEV catalogue is not available](#the-cisa-kev-catalogue-is-not-available). |

> **NOTICE:** Do not accept a scan with exit code 2 as a clean result. A missing
> finding is not evidence that the component has no vulnerability.

### OSV.dev or NVD cannot be reached

**Symptom:** Scan gaps with the reason `could not connect`, `request timed out`
or `request failed`, followed by gaps with the reason
`not queried: OSV.dev unreachable or not responding` or
`not queried: NVD unreachable or not responding`. The exit code is 2.

**Cause:** The host cannot open an HTTPS connection to `api.osv.dev` or
`services.nvd.nist.gov`. After 3 failures in sequence because a host cannot be
reached, bomscan stops to query that service. It records the remaining
components as gaps. This prevents a CI job that waits for many timeouts.

**Remedy:**

1. Make sure that the host can resolve and reach the services:

   ```bash
   curl -sS -o /dev/null -w '%{http_code}\n' https://api.osv.dev/v1/query \
     -H 'Content-Type: application/json' -d '{}'
   curl -sS -o /dev/null -w '%{http_code}\n' \
     'https://services.nvd.nist.gov/rest/json/cves/2.0?resultsPerPage=1'
   ```

   Any HTTP status code shows that the connection works. `000` shows that the
   connection failed.

2. Make sure that the firewall allows outgoing TCP port 443 to these hosts.

3. Do a check of the DNS resolution and the network path. Refer to
   [Host-level Linux diagnostics](#host-level-linux-diagnostics).

4. If the host has no internet access, use an offline scan. Refer to
   [Offline database failures](#offline-database-failures).

### TLS fails behind an inspecting proxy

**Symptom:** All online lookups fail with `request failed` or
`could not connect`, but `curl` to the same URL works on the same host.

**Cause:** bomscan trusts only the Mozilla root certificates that are built into
the binary. It does not use the certificate store of the operating system. A
network device that inspects TLS and signs certificates with a private
certificate authority is not trusted. You cannot add a certificate authority to
bomscan.

**Remedy:**

1. Ask the network administrator to exclude `api.osv.dev`,
   `services.nvd.nist.gov` and `www.cisa.gov` from TLS inspection.
2. If this is not possible, run the scan on a host with direct internet access,
   or use an offline scan.

### NVD is slow or limits the rate

**Symptom:** The scan takes a long time when many components go to NVD. Or scan
gaps have the reason
`rate limited (HTTP 429); set BOMSCAN_NVD_API_KEY or retry later` or
`HTTP 403; check BOMSCAN_NVD_API_KEY or retry later`.

**Cause:** NVD limits the request rate. bomscan sends one request at a time:

| Condition                    | Delay between requests |
| ---------------------------- | ---------------------- |
| No NVD API key               | 6.5 s                  |
| `BOMSCAN_NVD_API_KEY` is set | 0.65 s                 |

bomscan tries each page up to 3 times after HTTP 429, a server error (5xx) or a
timeout. HTTP 403 usually shows an API key that NVD does not accept. If the key
is empty or contains characters that are not valid in an HTTP header, bomscan
shows this message:

```text
Warning: BOMSCAN_NVD_API_KEY is empty or contains invalid characters; querying NVD without an API key.
```

**Remedy:**

1. Get an NVD API key from NVD.

2. Set the key in the environment of the scan:

   ```bash
   export BOMSCAN_NVD_API_KEY='<your-key>'
   ```

3. Make sure that the key has no spaces or line breaks in it.

4. Add a PURL to each component that has one. Components with a PURL of a type
   that OSV.dev covers go to OSV.dev, not to NVD.

5. Use `--nvd` only when you must query NVD for all components.

> **NOTICE:** Keep the NVD API key secret. Do not write it in a CI file, a
> script or a log. Use the secret store of your CI system.

### The results are truncated

**Symptom:** A scan gap with one of these reasons:

```text
results truncated (more than 10 result pages)
results truncated (<n> of <total> CVEs read); add a CPE to this SBOM entry to narrow the lookup
```

The first reason comes from OSV.dev, the second from NVD.

**Cause:** The query gave more results than bomscan reads for one component. For
NVD, this occurs most often with a keyword search: a component without a CPE is
searched by its name, and a common name matches many CVEs. bomscan keeps the
findings that it read, but it records the component as a gap.

**Remedy:**

1. Add a CPE (`cpe` field in CycloneDX, external reference in SPDX) to the
   component in the SBOM.
2. Add a PURL to the component if it has one.
3. Run the scan again.

### The CISA KEV catalogue is not available

**Symptom:** A scan gap
`[CISA KEV]: catalogue unavailable; known-exploited status not checked`.

**Cause:** bomscan could not download or read the CISA catalogue of known
exploited vulnerabilities from `www.cisa.gov`. Without the catalogue, the report
cannot show which findings are known to be exploited. bomscan records this gap
only when the scan has findings.

**Remedy:**

1. Make sure that the host can reach the catalogue:

   ```bash
   curl -sS -o /dev/null -w '%{http_code}\n' \
     https://www.cisa.gov/sites/default/files/feeds/known_exploited_vulnerabilities.json
   ```

2. If the result is not `200`, run the scan again later.

### Debian or Ubuntu components are not verified

**Symptom:**

```text
Note: <n> Debian/Ubuntu component(s) have no source package information (no usable `upstream` qualifier) and no findings. ...
```

The exit code does not change.

**Cause:** OSV.dev stores Debian and Ubuntu vulnerabilities under the source
package name. The PURL of the component gives only the binary package name and
has no `upstream` qualifier. OSV.dev can answer "no vulnerabilities" for a name
that it does not know.

**Remedy:** Make the SBOM with a generator that writes the `upstream` qualifier
in Debian and Ubuntu PURLs, for example
`pkg:deb/debian/libssl3@3.0.11-1~deb12u2?upstream=openssl`.

## Offline database failures

`bomscan scan --offline` uses the local SQLite database `~/.bomscan/vuln.db`.
The directory comes from the `HOME` environment variable. To read another
database file, pass it with `--db`, for example
`bomscan scan --offline --db /srv/bomscan/vuln.db sbom.json`. The checks below
then apply to that file. `--db` without `--offline` is a usage error (exit code
2).

### The database does not exist

**Symptom:**

```text
Error: Database error: Local vulnerability database not found at <path>. Run 'bomscan db update' first.
```

The exit code is 1.

**Cause:** The file `~/.bomscan/vuln.db` does not exist for the user that runs
the scan. A CI runner or a service account often has a different `HOME` from the
account that made the database.

**Remedy:**

1. Show the expected location:

   ```bash
   bomscan db info
   ```

2. Do one of these steps:

   - On a host with internet access, run `bomscan db update`.
   - On a host without internet access, import an exported database (see
     [The import rejects the file](#the-import-rejects-the-file)).

3. Run the scan as the same user, with the same `HOME`.

### The database is too old

**Symptom:**

```text
Error: Vulnerability database is <n> days old (last updated >30 days ago).
Run 'bomscan db update' to refresh, or pass --allow-stale to override.
```

The exit code is 2.

At 7 to 29 days, bomscan shows only
`Warning: Vulnerability database is <n> days old. Run 'bomscan db update' to refresh.`

**Cause:** The `last_updated` value in the database is 30 days or more in the
past. An old database does not contain new vulnerabilities.

**Remedy:**

1. Update the database:

   ```bash
   bomscan db update
   ```

2. On an isolated host, import a new export.

3. Use `--allow-stale` only if you accept that new vulnerabilities are not in
   the result. Record this decision.

### The update is incomplete

**Symptom:** `bomscan db update` shows lines such as
`FAILED: request timed out`, `FAILED: HTTP <code>` or
`FAILED: results truncated (more than 10 result pages)`, then
`Warning: UPDATE INCOMPLETE` with the list of failed packages, and exits with
code 2.

**Cause:** At least one seed package could not be fetched to its last result
page. bomscan keeps the advisories it read, but it does not change
`last_updated`: `bomscan db info` shows the previous date under `Last updated`
and the failed packages under `Seed packages`. A slow network can cause
timeouts: each request has 30 seconds.

**Remedy:**

1. Read the list of failed packages.
2. If a reason is `could not connect`, `request timed out` or `HTTP`, correct
   the network problem (see
   [OSV.dev or NVD cannot be reached](#osvdev-or-nvd-cannot-be-reached)).
3. Run `bomscan db update` again.
4. Make sure that `bomscan db info` shows `(complete)` after `Last attempt`.

> **NOTICE:** The offline database has less coverage than an online scan.
> Components that are not in the database give no findings. A clean offline
> result is not a complete scan.

### The home directory is not known

**Symptom:** `Error: Could not determine home directory (HOME not set)`. The
exit code is 1.

**Cause:** The `HOME` environment variable is not set. This occurs in some
container images, systemd services and cron jobs.

**Remedy:** Set `HOME` to a directory that the user can write:

```bash
export HOME=/var/lib/bomscan
bomscan db info
```

### The database directory cannot be made

**Symptom:** `Error: Failed to create DB directory: <path>: Permission denied`
or `Error: Database error: Failed to open DB: <detail>`.

**Cause:** The user cannot write to `$HOME`, or `~/.bomscan/vuln.db` belongs to
a different user.

**Remedy:**

1. Do a check of the owner and the permissions:

   ```bash
   ls -ld "$HOME" "$HOME/.bomscan" "$HOME/.bomscan/vuln.db"
   ```

2. Give the directory and the file to the user that runs bomscan, or set `HOME`
   to a directory that the user owns.

### The export fails

**Symptom:** One of these messages:

```text
Error: Local vulnerability database not found at <path>.
Run 'bomscan db update' first to download vulnerability data.
Error: Failed to copy database from <source> to <target>
```

**Cause:** There is no local database, or the target path cannot be written.

**Remedy:**

1. Run `bomscan db update`.

2. Make sure that the target directory exists and that the user can write to it.

3. Run the export again:

   ```bash
   bomscan db export bomscan-vuln.db
   ```

### The import rejects the file

**Symptom:** One of these messages. The exit code is 1.

- `Error: Import file not found: <path>`
- `Error: Database error: File is not a valid SQLite database: <detail>`
- `Error: Database error: Failed to query database schema: <detail>`
- `Error: Invalid bomscan database: missing 'vulnerabilities' table.`
- `Error: Invalid bomscan database: missing 'metadata' table.`
- `Error: Database error: Invalid bomscan database: 'vulnerabilities'`
  `table has unexpected schema: <detail>`

**Cause:** The file is not a database that `bomscan db export` made, or the file
was damaged during the transfer.

**Remedy:**

1. Make sure that the file was made with `bomscan db export`.

2. Compare a checksum of the file on the source host and on the target host:

   ```bash
   sha256sum bomscan-vuln.db
   ```

3. If the checksums are not the same, transfer the file again.

4. Import the file:

   ```bash
   bomscan db import bomscan-vuln.db
   ```

> **NOTICE:** The import replaces `~/.bomscan/vuln.db`. Export the current
> database first if you must keep it.

## Upload failures (`--sync`)

`bomscan scan --sync` sends the report to `POST /api/v1/scans` on the server in
`--server` or `BOMSCAN_SERVER_URL`. All errors in this section give exit code 1.

> **NOTICE:** Data sent to an external host. If you do not set `--server` or
> `BOMSCAN_SERVER_URL`, the report goes to `https://api.shieldbom.com`. This
> host is not part of this repository. Set the server URL every time you use
> `--sync`.

### The API key is missing

**Symptom:**

```text
Error: --sync requires an API key. Set --api-key or BOMSCAN_API_KEY environment variable.
Register at your bomscan server: POST /api/v1/auth/register
```

**Cause:** `--sync` was given without `--api-key` and without `BOMSCAN_API_KEY`.
bomscan stops before it reads the SBOM.

**Remedy:**

1. Get an API key from your server (`POST /api/v1/auth/register`).

2. Set the key in the environment:

   ```bash
   export BOMSCAN_API_KEY='<your-key>'
   ```

3. Run the scan again.

### The server refuses the API key

**Symptom:** `Error: Authentication failed: invalid API key`.

**Cause:** The server answered HTTP 401. The key is not known to this server,
the key is revoked, or the key has extra characters.

**Remedy:**

1. Make sure that `--server` points to the server that issued the key.
2. Make sure that the key starts with `sk_live_` and has no spaces or line
   breaks.
3. If you lost the key, register again. The server shows a key only one time.

### The server cannot be reached

**Symptom:** `Error: Failed to connect to bomscan server` followed by the cause.

**Cause:** The URL is incorrect, the server is stopped, or a firewall blocks the
connection. The URL must contain the scheme, for example
`http://bomscan.example.internal:3000`.

**Remedy:**

1. Make sure that the server is running:

   ```bash
   curl -sS http://bomscan.example.internal:3000/health
   ```

   The correct response is `ok`.

2. Make sure that the URL in `--server` has the correct scheme, host and port.

3. If you use `https://`, make sure that the certificate of the reverse proxy is
   signed by a public certificate authority. bomscan trusts only the bundled
   Mozilla root certificates.

### The server rejects the report

**Symptom:** `Error: Server returned <status>: <body>`.

**Cause:** The server answered with a status that is not 2xx and not 401.

**Remedy:** Find the status in [HTTP status reference](#http-status-reference).
A frequent cause is `413 Payload Too Large`: the server accepts a request body
of at most 2 MiB, and the report of a large SBOM can be larger. In this case,
split the SBOM and upload each report.

### The response cannot be read

**Symptom:** `Error: Failed to parse server response`.

**Cause:** The server answered 2xx, but the body is not the expected JSON. The
URL can point to a different service, for example a web page of a reverse proxy.

**Remedy:** Make sure that `--server` points to `bomscan-server` and not to a
different service.

## Server failures

`bomscan-server` listens on `0.0.0.0:3000` with plain HTTP. It opens the SQLite
file `bomscan-server.db` in its working directory and makes the file if it does
not exist. The address, the port and the file name are fixed in the code. Set
`RUST_LOG=info` to see the start message
`bomscan server listening on 0.0.0.0:3000`.

### Port 3000 is in use

**Symptom:** The server stops immediately with `Error: Address already in use`
and an operating system error number.

**Cause:** A different process (or a second `bomscan-server`) uses the TCP port
3000\.

**Remedy:**

1. Find the process that uses the port:

   ```bash
   ss -ltnp 'sport = :3000'
   ```

2. Stop that process, or move it to a different port.

3. Start `bomscan-server` again.

The port is fixed. To publish the API on a different port, put a reverse proxy
or a container port mapping in front of the server.

### The database file cannot be opened

**Symptom:** The server stops immediately with an `Error:` message from SQLite,
for example `unable to open database file` or
`attempt to write a readonly database`.

**Cause:** The service user cannot write to the working directory or to
`bomscan-server.db`. SQLite must also make journal files next to the database
file, so the directory must be writable.

**Remedy:**

1. Find the working directory of the service. For a systemd service, read
   `WorkingDirectory=`:

   ```bash
   systemctl show -p WorkingDirectory bomscan-server.service
   ```

2. Do a check of the owner and the permissions:

   ```bash
   ls -ld /var/lib/bomscan /var/lib/bomscan/bomscan-server.db
   ```

3. Give the directory and the file to the service user.

4. If the host uses SELinux, do a check for AVC denials (see
   [Mandatory access control and syscall filtering](#mandatory-access-control-and-syscall-filtering)).

5. Start the server again.

In this example, `/var/lib/bomscan` is the working directory and
`bomscan-server.service` is the unit name. Use the values of your installation.

> **NOTICE:** Do not start the server from a different directory by accident.
> The server then makes a new, empty `bomscan-server.db`, and the accounts and
> scans seem to be lost. They are still in the old file.

### A request stops all later requests

**Symptom:** After one failed request, the server closes the connection of each
later request to a database route without a response. `/health` still answers
`ok`.

**Cause:** The server uses one SQLite connection behind a lock. If a request
handler stops unexpectedly while it holds the lock, the lock becomes unusable
for all later requests.

**Remedy:**

1. Read the server log for the first error (see
   [Reading the systemd journal](#reading-the-systemd-journal)).
2. Restart the server.
3. Report the first error with the request that caused it.

### HTTP status reference

| Status | Body                                       | Cause                                                     | Remedy                                                                   |
| ------ | ------------------------------------------ | --------------------------------------------------------- | ------------------------------------------------------------------------ |
| 400    | `{"error":"invalid email"}`                | `email` is empty or has no `@`                            | Send a valid address.                                                    |
| 400    | `{"error":"email already registered"}`     | The address has an account                                | Use the existing key. The server shows a key only one time.              |
| 400    | plain text                                 | The body is not valid JSON                                | Make sure that the body is valid JSON.                                   |
| 401    | `{"error":"missing Authorization header"}` | No `Authorization` header                                 | Send `Authorization: Bearer <api_key>`.                                  |
| 401    | `{"error":"invalid Authorization format"}` | The header does not start with `Bearer` and one space     | Send `Authorization: Bearer <api_key>`.                                  |
| 401    | `{"error":"invalid or revoked API key"}`   | The key is not known or is revoked                        | Use a valid key.                                                         |
| 401    | JSON error                                 | Unknown path, sent without a valid key                    | Send a valid key, then make sure that the path is correct.               |
| 404    | empty                                      | Unknown path, sent with a valid key                       | Make sure that the path starts with `/api/v1/` and is spelled correctly. |
| 404    | `{"error":"scan <id> not found"}`          | The scan does not exist or belongs to a different account | Use an ID from `GET /api/v1/scans` of the same account.                  |
| 405    | empty, `Allow` header                      | The path is known, but the method is not                  | Use a method from the `Allow` header.                                    |
| 413    | plain text                                 | The body is larger than 2 MiB                             | Make the body smaller. For `--sync`, split the SBOM.                     |
| 415    | plain text                                 | `Content-Type` is not `application/json`                  | Send `Content-Type: application/json`.                                   |
| 422    | plain text                                 | Valid JSON with a missing or incorrect field              | Send the fields that the endpoint requires (see `REFERENCE.md`).         |
| 500    | `{"error":"<message>"}`                    | A database error                                          | Read the server log. Do a check of the database file.                    |

For the full API description, refer to [REFERENCE.md](../REFERENCE.md).

## Output failures

### The report ends with `Broken pipe`

**Symptom:** `bomscan scan` stops with `Error: Broken pipe (os error 32)` and
exit code 1. The report is cut short.

**Cause:** The program that reads the output closed it before bomscan finished
writing, for example `head`, `less` that was quit early, or a CI step that
stopped reading. bomscan 0.3.8 and older stopped with a panic
(`failed printing to stdout`) and exit code 101 in this case.

**Remedy:**

1. Write the report to a file and read the file:

   ```bash
   bomscan scan sbom.json --format json > report.json
   ```

2. If a pipeline must use the exit code, do not decide on it when standard error
   shows `Broken pipe`: the scan result is not complete.

## Project setup failures

### `bomscan init` refuses to write a file

**Symptom:** `Error: <path> already exists. Use --force to overwrite.` The exit
code is 1.

**Cause:** `bomscan init` does not replace a file that exists, for example
`bomscan.toml` or the CI workflow file.

**Remedy:**

1. Compare the existing file with the file that `init` makes.

2. Keep the existing file, or run the command again with `--force`:

   ```bash
   bomscan init --force
   ```

> **NOTICE:** `--force` replaces the existing files. Your changes in these files
> are lost. Commit the files to version control before you use `--force`.

## Host-level Linux diagnostics

For host-level CPU / memory / disk / network / systemd / kernel troubleshooting,
see [Trouble Shooting Linux](Trouble_Shooting_Linux.md).

## Reading the systemd journal

For querying service, kernel and boot logs — priority filters, field matches,
retention — see
[Operations & Security Guide journalctl](Operations_&_Security_Guide_journalctl.md).

## SSH access problems

For connection, authentication, authorization, forwarding and hardening problems
— including the lockout-recovery paths — see
[Operations & Security Guide ssh](Operations_&_Security_Guide_ssh.md).

## Mandatory access control and syscall filtering

For label-based MAC — contexts, booleans, port labels, AVC denials — see
[Operations & Security Guide SELinux](Operations_&_Security_Guide_SELinux.md).
For syscall filtering — allow-lists, the ENOSYS rule, container and systemd
profiles — see
[Operations & Security Guide seccomp](Operations_&_Security_Guide_seccomp.md).

## Log rotation

For rotation policy, state files and locking, see
[Operations & Security Guide logrotate](Operations_&_Security_Guide_logrotate.md).

## References

Specifications and services:

- [SPDX 2.3 specification](https://spdx.github.io/spdx-spec/v2.3/)
- [CycloneDX specification overview](https://cyclonedx.org/specification/overview/)
- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [NVD API key request](https://nvd.nist.gov/developers/request-an-api-key)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: CPE 2.3 naming specification](https://csrc.nist.gov/pubs/ir/7695/final)
- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)
- [OWASP XML External Entity Prevention Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/XML_External_Entity_Prevention_Cheat_Sheet.html)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Libraries and tools:

- [tracing-subscriber `EnvFilter` (`RUST_LOG` syntax)](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
- [axum `DefaultBodyLimit` (2 MiB request body limit)](https://docs.rs/axum/latest/axum/extract/struct.DefaultBodyLimit.html)
- [SQLite result and error codes](https://www.sqlite.org/rescode.html)
- [curl manual](https://curl.se/docs/manpage.html)
- [ss(8) manual page](https://man7.org/linux/man-pages/man8/ss.8.html)
- [systemctl manual](https://www.freedesktop.org/software/systemd/man/latest/systemctl.html)
- [GNU coreutils: sha2 utilities (`sha256sum`)](https://www.gnu.org/software/coreutils/manual/html_node/sha2-utilities.html)
- [GNU coreutils: `ls` invocation](https://www.gnu.org/software/coreutils/manual/html_node/ls-invocation.html)
- [GNU grep manual](https://www.gnu.org/software/grep/manual/grep.html)
- [file(1) manual page](https://man7.org/linux/man-pages/man1/file.1.html)

Related documents in this repository:

- [bomscan reference: commands, options and HTTP API](../REFERENCE.md)
- [User guide](User_Guide.md)
- [Administrator guide](Administrator_Guide.md)
- [arc42 section 11: risks and technical debt](arc42/en/11-risks-and-technical-debt.md)
- [Trouble Shooting Linux](Trouble_Shooting_Linux.md)
