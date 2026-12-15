# run.sh

Render the shieldbom reports from fixtures and run the Playwright suite on them.

## Overview

shieldbom has no web UI; its browser-facing output is the HTML scan report and
the EU CRA report. This runner (skills/playwright, posture B):

- builds the fixture vulnerability database from test/fixtures/vuln-db.sql and
  imports it into a throw-away HOME, so every report is rendered offline from
  fixed data;
- renders four reports with SHIELDBOM_BIN: the example SBOM as HTML and as CRA
  report, and the XSS probe SBOM as HTML and as CRA report with script in the
  product metadata;
- creates a stable self-signed development certificate (CN and SAN localhost,
  CA:TRUE) once and reuses it until it is about to expire, so TLS verification
  stays ON and Node trusts it via NODE_EXTRA_CA_CERTS;
- serves the reports over HTTPS with serve-reports.mjs, waits for /health, runs
  Playwright against `https://localhost:PORT` and stops the server again, also
  when the run fails or is interrupted.

Arguments after -- are passed to `playwright test` unchanged.

## Index

- [`ensure_dev_certificate`](#ensure_dev_certificate)
- [`render_report`](#render_report)
- [`build_site`](#build_site)
- [`start_server`](#start_server)

### `ensure_dev_certificate`

Create the dev certificate, or reuse it while it is valid for another day.

#### Arguments

- **$1** (string): Directory holding dev-cert.pem and dev-key.pem.

### `render_report`

Render one report with shieldbom; findings (exit 1) are expected.

#### Arguments

- **$1** (string): Output file.
- **...** (string): The remaining arguments are passed to `shieldbom scan`.

### `build_site`

Build the fixture database and render the four reports into a directory.

#### Arguments

- **$1** (string): Site directory.

### `start_server`

Start the HTTPS report server and wait until /health answers.

#### Arguments

- **$1** (string): Site directory.
- **$2** (string): Directory holding dev-cert.pem and dev-key.pem.
- **$3** (int): Port.
