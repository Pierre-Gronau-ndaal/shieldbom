# ShieldBOM user guide

English | [Deutsch](User_Guide.de.md) | [Français](User_Guide.fr.md) |
[Español](User_Guide.es.md) | [Italiano](User_Guide.it.md)

This guide shows how to scan an SBOM with the `shieldbom` command and how to
read the results. It also shows how to stop a CI pipeline with the exit code and
how to send scans to a `shieldbom-server`. The guide applies to ShieldBOM 0.3.5.

For every option, default value and API field, see the
[reference](../REFERENCE.md). To install and operate the server, see the
[administrator guide](Administrator_Guide.md). To find the cause of a failure,
see the [troubleshooting guide](Troubleshooting_Guide.md).

## What ShieldBOM checks

ShieldBOM reads a software bill of materials (SBOM) and does two checks on each
component:

- **Vulnerabilities.** ShieldBOM compares the name, the version, the package URL
  (PURL) and the CPE of the component with public vulnerability data.
- **Licenses.** ShieldBOM finds copyleft licenses, missing licenses and license
  identifiers that it does not know.

ShieldBOM does not change the SBOM file. The results go to standard output.
Progress messages, warnings and notes go to standard error.

### Supported SBOM formats

| Format    | Versions          | File name endings detected |
| --------- | ----------------- | -------------------------- |
| SPDX      | 2.3 (JSON)        | `.spdx.json`               |
| SPDX      | 2.3 (tag-value)   | `.spdx`, `.spdx.tv`        |
| CycloneDX | 1.4 to 1.7 (JSON) | `.cdx.json`, `.bom.json`   |
| CycloneDX | 1.4 to 1.7 (XML)  | `.cdx.xml`, `.bom.xml`     |

If the file name has a different ending, ShieldBOM examines the content. A JSON
file with `spdxVersion` is SPDX. A JSON file with `bomFormat` is CycloneDX. A
file that starts with `SPDXVersion:` is SPDX tag-value. An XML file that
contains `cyclonedx` is CycloneDX XML.

ShieldBOM accepts files of up to 50 MiB and up to 100,000 components. For the
CycloneDX fields that ShieldBOM reads, see the [README](../README.md).

### Vulnerability sources

| Source   | When ShieldBOM uses it                                        |
| -------- | ------------------------------------------------------------- |
| OSV.dev  | For each component with a PURL type that OSV.dev covers       |
| NVD      | For components without such a PURL, and for all with `--nvd`  |
| CISA KEV | For each online scan, to mark known exploited vulnerabilities |

An online scan needs a network connection to these services. An offline scan
uses only a local copy of vulnerability data. The offline scan does not use the
CISA KEV catalog.

## Prerequisites

- An installed `shieldbom` command. The [README](../README.md) gives the
  installation procedure.
- An SBOM file in one of the supported formats.
- For an online scan: a network connection to OSV.dev, the NVD and the CISA KEV
  catalog.

## Examine the installed version

1. Show the version:

   ```bash
   shieldbom version
   ```

   The output is similar to:

   ```text
   shieldbom 0.3.5
   ```

## Validate an SBOM file

Validate a file before you scan it. The validation reads the file and counts the
components. It does not look for vulnerabilities.

1. Validate the SPDX example file:

   ```bash
   shieldbom validate examples/smart-gateway-firmware.spdx.json
   ```

   The output is:

   ```text
   Valid SPDX 2.3 (JSON) with 9 components
   ```

2. If the output starts with `Validation failed:`, the format is not supported
   or the file is not correct. Correct the SBOM file. Then do step 1 again.

The exit code is 0 for a valid file and 2 for a file that is not valid.

## Scan the example SBOM files

The `examples/` directory contains one firmware product in two formats. The
[examples README](../examples/README.md) describes the components.

1. Scan the SPDX example:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json
   ```

2. Scan the CycloneDX example:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json
   ```

3. Read the table in the output. The section "Read the scan results" in this
   guide explains the table.

The examples contain a BusyBox component with the license `GPL-2.0-only`. Thus,
each scan of the examples shows a license issue. A complete scan of the examples
gives exit code 1.

## Scan your SBOM file

1. Scan the file:

   ```bash
   shieldbom scan your-product.spdx.json
   ```

2. Read the lines on standard error. The first line gives the number of
   components and the detected format:

   ```text
   Parsed 9 components from "your-product.spdx.json" (SPDX 2.3 (JSON))
   ```

3. Read the results on standard output.

4. Examine the exit code:

   ```bash
   echo $?
   ```

To query the NVD for all components, add `--nvd`. The NVD limits the rate of
requests. Thus, a scan with `--nvd` is slower. To get a higher rate limit, set
an NVD API key in the `SHIELDBOM_NVD_API_KEY` environment variable before you
scan.

## Select an output format

Use `--format` (short form `-f`) to select the format of the results. The
default format is `table`.

| Format  | Content                                     | Use                     |
| ------- | ------------------------------------------- | ----------------------- |
| `table` | Text table for a terminal                   | Manual review           |
| `json`  | The full analysis report as JSON            | Scripts, server upload  |
| `sarif` | SARIF 2.1.0                                 | Code scanning tools     |
| `html`  | HTML report                                 | Review in a web browser |
| `cra`   | HTML report for the EU Cyber Resilience Act | Technical documentation |

All formats write to standard output. To keep a report, send standard output to
a file.

1. Write a JSON report:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format json > report.json
   ```

2. Write an HTML report:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format html > report.html
   ```

3. Open `report.html` in a web browser.

### Create a CRA report

The `cra` format needs the identification of the product and the manufacturer.

1. Write the CRA report with the product data:

   ```bash
   shieldbom scan sbom.spdx.json --format cra --product-name "Smart Gateway" --product-version "2.4.1" --manufacturer "Example Manufacturer" --support-period "5 years from 2026-01-01" --update-mechanism "Signed OTA over HTTPS" > cra-report.html
   ```

2. Read standard error. If a value is missing, ShieldBOM shows this warning:

   ```text
   Warning: incomplete product identification (--product-name, --product-version, --manufacturer missing). The CRA report will contain placeholders and is marked as not suitable for compliance use.
   ```

3. If the warning shows, add the missing options. Then do step 1 again.

> **NOTICE:** The CRA report does not certify conformity with the EU Cyber
> Resilience Act. You are responsible for your compliance decisions.

### Write a status badge

1. Add `--badge` and a path for the SVG file:

   ```bash
   shieldbom scan sbom.cdx.json --badge shieldbom-badge.svg
   ```

2. Copy the README snippet that ShieldBOM writes to standard error.

## Read the scan results

The `table` format has these parts:

- A header with the file, the detected format and the number of components.
- A summary line with the number of critical, high, medium and low findings.
- The section `Vulnerabilities`. Each line shows the severity, the vulnerability
  ID, the component and the version. The next lines show a short description
  and, if available, the data in the table below.
- The section `License Issues`. Each line shows the issue type, the component,
  the version and a description.
- The line `No issues found.` if the scan is complete and has no findings.

ShieldBOM writes a disclaimer to standard error after the table.

| Line under a finding | Meaning                                                     |
| -------------------- | ----------------------------------------------------------- |
| `Fix: upgrade to`    | The first version that corrects the vulnerability           |
| `CISA KEV`           | The vulnerability is in the CISA known exploited catalog    |
| `Unconfirmed:`       | The NVD data does not confirm that this version is affected |

Example license issue from the example files:

```text
  [Copyleft] busybox @ 1.36.0 - Copyleft license 'GPL-2.0-only' detected - may conflict with proprietary distribution
```

### Severity levels

ShieldBOM uses these severity levels: `CRITICAL`, `HIGH`, `MEDIUM`, `LOW`,
`NONE` and `UNKNOWN`. A finding has the level `UNKNOWN` if the source gives no
severity. The summary line does not count `UNKNOWN` findings.

### Warnings and notes on standard error

Read standard error after each scan. These messages tell you that a result is
not complete:

| Message starts with            | Meaning                                                     |
| ------------------------------ | ----------------------------------------------------------- |
| `Warning: SCAN INCOMPLETE`     | One or more lookups failed. The exit code is 2.             |
| `Note: ... Debian/Ubuntu`      | Some Debian or Ubuntu packages have no source package data. |
| `Note: offline scan.`          | Only the local data was used. CISA KEV was not checked.     |
| `Warning: No components found` | The SBOM has no components. The exit code is 2.             |

A result with no findings does not prove that a component has no
vulnerabilities.

## License issues

ShieldBOM reports three types of license issue:

| Type in JSON       | Type in the table | Cause                                          |
| ------------------ | ----------------- | ---------------------------------------------- |
| `CopyleftDetected` | `Copyleft`        | A copyleft license, for example `GPL-2.0-only` |
| `MissingLicense`   | `Missing License` | The component has no license                   |
| `UnknownLicense`   | `Unknown License` | ShieldBOM does not know the license identifier |

ShieldBOM ignores `LicenseRef-` identifiers, `NOASSERTION` and `NONE`. A
copyleft license is not an error. It can conflict with the distribution of
proprietary software. Examine each copyleft finding with your legal team.

Each license issue sets the exit code to 1. The `--severity` option does not
change this behavior.

## Scan without a network connection

An offline scan uses a local vulnerability database in `~/.shieldbom/vuln.db`.
The `db update` command fills this database from OSV.dev for a fixed list of
packages. Thus, an offline scan finds fewer vulnerabilities than an online scan.

### Prepare the local database

Do these steps on a computer with a network connection.

1. Download the vulnerability data:

   ```bash
   shieldbom db update
   ```

2. Show the status of the database:

   ```bash
   shieldbom db info
   ```

3. Make sure that the line `Last updated:` shows the current date.

### Move the database to a computer without a network connection

1. On the connected computer, export the database:

   ```bash
   shieldbom db export vuln-db.sqlite
   ```

2. Copy `vuln-db.sqlite` to the computer without a network connection.

3. On that computer, import the file:

   > **NOTICE:** The import replaces the local database in
   > `~/.shieldbom/vuln.db`. Export the current database first if you must keep
   > it.

   ```bash
   shieldbom db import vuln-db.sqlite
   ```

4. Make sure that the output shows `Database imported successfully.`

### Run an offline scan

1. Scan the file in offline mode:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json --offline
   ```

2. Read the warnings about the age of the database:

   | Age of the database | Result                                     |
   | ------------------- | ------------------------------------------ |
   | Less than 7 days    | No message                                 |
   | 7 to 29 days        | A warning. The scan continues.             |
   | 30 days or more     | An error. The scan stops with exit code 2. |

3. If the database is 30 days old or older, update the database. If you cannot
   update the database, add `--allow-stale` to the command.

If the local database does not exist, the offline scan stops with this message:

```text
Error: Database error: Local vulnerability database not found at /home/user/.shieldbom/vuln.db. Run 'shieldbom db update' first.
```

## Use the exit code in a CI pipeline

The `scan` command gives one of these exit codes:

| Exit code | Meaning                                                                  |
| --------- | ------------------------------------------------------------------------ |
| 0         | The scan is complete. No finding is at or above the threshold.           |
| 1         | A vulnerability is at or above the threshold, or a license issue exists. |
| 2         | The input is not valid, or the scan is not complete.                     |

Exit code 2 has priority over exit code 1. A scan that is not complete gives
exit code 2, also if the scan found vulnerabilities.

Some other errors also give exit code 1. Examples are a missing local database
in offline mode and a failed upload with `--sync`. Read standard error to find
the cause.

### Set the severity threshold

The `--severity` option sets the threshold for the exit code. The values are
`critical`, `high`, `medium`, `low` and `none`. The default value is `medium`.

The threshold does not filter the report. The report always shows all findings.
A finding with the level `UNKNOWN` is always at or above the threshold.

1. Stop the pipeline only for high and critical findings:

   ```bash
   shieldbom scan sbom.cdx.json --severity high
   ```

### Add ShieldBOM to a CI pipeline

The `init` command writes a CI configuration and a `shieldbom.toml` file in the
current directory.

1. Go to the root directory of your project.

2. Create the GitHub Actions workflow:

   ```bash
   shieldbom init --ci github
   ```

   The command writes `.github/workflows/shieldbom.yml` and `shieldbom.toml`.

3. For GitLab CI, use `--ci gitlab` instead. The command writes
   `gitlab-shieldbom.yml`. Copy the job from this file into `.gitlab-ci.yml`.

4. Open the workflow file. Change `sbom.cdx.json` to the path of your SBOM.

5. Commit the files and push them.

If a file exists, `init` stops with an error. To replace the file, add
`--force`.

> **NOTICE:** In ShieldBOM 0.3.5, the `scan` command does not read
> `shieldbom.toml`. Give the options on the command line.

## Use the server API

A `shieldbom-server` keeps scan results for each account. The server listens on
port 3000 and uses plain HTTP. In the examples, the server URL is
`http://localhost:3000`. Use the URL that your administrator gives you.

All request and response bodies are JSON. An error response has one field,
`error`, for example `{"error":"invalid email"}`.

### Get an API key

1. Register an account with your email address:

   ```bash
   curl -s -X POST http://localhost:3000/api/v1/auth/register -H 'Content-Type: application/json' -d '{"email":"user@example.com"}'
   ```

2. Read the response. The response is similar to:

   ```json
   {"account_id":"acc_a05d7e0f-a029-40c0-b416-f177fb735a83","email":"user@example.com","api_key":"sk_live_...","key_prefix":"sk_live_98273a9","plan":"free"}
   ```

3. Keep the value of `api_key` in a secret store.

   > **NOTICE:** The server shows the API key one time only. The server keeps
   > only a hash of the key. If you lose the key, you cannot get it again.

4. Set the key in the environment of your shell:

   ```bash
   export SHIELDBOM_API_KEY='sk_live_...'
   ```

You can register each email address one time only. A second registration gives
HTTP 400 with `email already registered`.

### Send a scan with the shieldbom command

1. Set the URL of your server:

   ```bash
   export SHIELDBOM_SERVER_URL=http://localhost:3000
   ```

2. Scan the file and send the result:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json --sync
   ```

3. Make sure that standard error shows a line similar to:

   ```text
   Scan uploaded successfully (id: a7df5326-a05e-4ef7-9e93-b4be9263497e, components: 9, vulns: 24)
   ```

> **NOTICE:** If you do not set `SHIELDBOM_SERVER_URL` or `--server`, `--sync`
> sends the result to `https://api.shieldbom.com`.

### Send a scan with curl

1. Write the scan result as JSON:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format json > report.json
   ```

2. Send the file to the server:

   ```bash
   curl -s -X POST http://localhost:3000/api/v1/scans -H "Authorization: Bearer $SHIELDBOM_API_KEY" -H 'Content-Type: application/json' --data-binary @report.json
   ```

3. Read the response. The field `id` identifies the scan on the server.

### List your scans

The server shows only the scans of your account. The newest scan is first.

1. Get the first page of scans:

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" 'http://localhost:3000/api/v1/scans'
   ```

2. Get the next page. Set `offset` to the number of scans that you already have:

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" 'http://localhost:3000/api/v1/scans?limit=20&offset=20'
   ```

3. Do step 2 again with a larger `offset` until the response is `[]`.

| Parameter | Default | Permitted values                                                 |
| --------- | ------- | ---------------------------------------------------------------- |
| `limit`   | 20      | 1 to 100. A smaller value becomes 1. A larger value becomes 100. |
| `offset`  | 0       | 0 or more. A negative value becomes 0.                           |

Each item in the list has the counts of the scan: `total_components`,
`total_vulns`, `critical_count`, `high_count`, `medium_count`, `low_count` and
`license_issues`.

### Get one scan

1. Get the scan with its ID:

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" http://localhost:3000/api/v1/scans/a7df5326-a05e-4ef7-9e93-b4be9263497e
   ```

2. Read the field `report`. This field contains the full analysis report.

If the scan does not exist in your account, the server gives HTTP 404.

### API errors

| HTTP status | `error` value                  | Cause                                      |
| ----------- | ------------------------------ | ------------------------------------------ |
| 400         | `invalid email`                | The email address is empty or has no `@`   |
| 400         | `email already registered`     | An account for this email address exists   |
| 401         | `missing Authorization header` | The request has no `Authorization` header  |
| 401         | `invalid Authorization format` | The header does not start with `Bearer`    |
| 401         | `invalid or revoked API key`   | The server does not know the API key       |
| 404         | `scan <id> not found`          | The scan ID does not exist in your account |

If the body of `POST /api/v1/scans` is not a ShieldBOM JSON report, the server
gives HTTP 422 with a plain text message.

## Related documents

- [Reference](../REFERENCE.md): all commands, options, environment variables and
  API fields.
- [README](../README.md): installation and product overview.
- [Examples README](../examples/README.md): the example SBOM files.
- [Administrator guide](Administrator_Guide.md): install and operate
  `shieldbom-server`.
- [Troubleshooting guide](Troubleshooting_Guide.md): causes and corrections of
  failures.

## References

Specifications and services:

- [SPDX 2.3 specification](https://spdx.github.io/spdx-spec/v2.3/)
- [CycloneDX specification overview](https://cyclonedx.org/specification/overview/)
- [OSV schema](https://ossf.github.io/osv-schema/)
- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: CPE 2.3 naming specification](https://csrc.nist.gov/pubs/ir/7695/final)
- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)
- [OASIS SARIF 2.1.0 specification](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)
- [Regulation (EU) 2024/2847, the Cyber Resilience Act](https://eur-lex.europa.eu/eli/reg/2024/2847/oj)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Tools:

- [curl manual](https://curl.se/docs/manpage.html)

Related documents in this repository:

- [ShieldBOM reference: commands, options and HTTP API](../REFERENCE.md)
- [Administrator guide](Administrator_Guide.md)
- [Troubleshooting guide](Troubleshooting_Guide.md)
- [Developer guide](Developer_Guide.md)
- [arc42 architecture documentation](arc42/en/)
