# Overview

## What this project does

bomscan is a command-line SBOM vulnerability scanner for embedded and IoT
software. It reads an SPDX 2.3 or CycloneDX 1.4 to 1.7 file, looks up every
component in OSV.dev and the NVD, marks findings that are in the CISA Known
Exploited Vulnerabilities catalogue, checks licenses, and writes a table, JSON,
SARIF, HTML or EU CRA report. The exit code is meant for CI pipelines. bomscan
is a fork of ShieldBOM (see the package descriptions in `crates/*/Cargo.toml`).

The core rule of the design: a result that could not be checked completely is
never shown as clean (see [scan-completeness](concepts/scan-completeness.md)).

## Architecture at a glance

One scan, in order (`commands::scan` in `crates/bomscan-cli/src/main.rs`):

1. [parser](entities/parser.md) turns the file into a list of `Component` values
   ([data-model](entities/data-model.md)).
2. [vuln-router](entities/vuln-router.md) sends each component to the
   [osv-client](entities/osv-client.md), the
   [nvd-client](entities/nvd-client.md), or both, merges the findings and adds
   KEV status. With `--offline`, the
   [local-database](entities/local-database.md) answers instead (see
   [offline-mode](concepts/offline-mode.md)).
3. The license check runs on the same components.
4. [report](entities/report.md) renders the `AnalysisReport`; the exit code
   comes from `AnalysisReport::exit_code`.

Cross-cutting pieces:

- [http-tls](entities/http-tls.md): every outbound client uses rustls with
  *ring* and the bundled Mozilla roots.
- [capfs](entities/capfs.md): every file write goes through a `cap_std`
  directory capability.
- [version](entities/version.md): version parsing and range checks for matching.
- [self-update](entities/self-update.md): `--check-update` and `--self-update`
  against the GitLab release host.
- [server](entities/server.md): an optional API that stores uploaded scan
  results (`scan --sync`).

The three crates: `bomscan-core` (library), `bomscan-cli` (package `bomscan`,
binary and library `bomscan_cli`) and `bomscan-server` (not published). See
[codemap](codemap.md).

## Where to start

- To use bomscan: [README.md](../../../README.md),
  [QUICKSTART.md](../../../QUICKSTART.md) and the
  [User Guide](../../User_Guide.md).
- To run it in production or air-gapped: the
  [Administrator Guide](../../Administrator_Guide.md).
- To change the code: the [Developer Guide](../../Developer_Guide.md),
  [CONTRIBUTING.md](../../../CONTRIBUTING.md), then [codemap](codemap.md) and
  [testing-strategy](concepts/testing-strategy.md).
- For architecture decisions:
  [arc42](../../arc42/en/01-introduction-and-goals.md) and the
  [threat model](../../threat-model/stride.md).
- For flags and formats: [REFERENCE.md](../../../REFERENCE.md); for problems:
  the [Troubleshooting Guide](../../Troubleshooting_Guide.md).
