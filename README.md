# bomscan

[English](README.md) · [Deutsch](LIESMICH.md) · [Français](LISEZMOI.md) ·
[Español](LEEME.md) · [Italiano](LEGGIMI.md)

bomscan is a command-line SBOM vulnerability scanner and license checker for
teams that ship embedded and IoT software.

[![CI](https://github.com/Pierre-Gronau-ndaal/shieldbom/actions/workflows/ci.yml/badge.svg)](https://github.com/Pierre-Gronau-ndaal/shieldbom/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/Pierre-Gronau-ndaal/shieldbom)](https://github.com/Pierre-Gronau-ndaal/shieldbom/blob/master/LICENSE)

![bomscan demo: a scan of an example SBOM in a terminal](assets/demo.gif)

bomscan parses SBOM files (SPDX, CycloneDX), matches the components against
known vulnerabilities and detects license conflicts. It is a single binary. It
is built for embedded and IoT teams who work with C/C++ supply chains,
cross-compiled dependencies and air-gapped build environments.

This repository is a fork of
[kazu11max17/shieldbom](https://github.com/kazu11max17/shieldbom) by Kazuma
Koga. The upstream project is called ShieldBOM; this fork is renamed to bomscan.

## Features

- **SBOM parsing**: SPDX 2.3 (JSON, tag-value) and CycloneDX 1.4 to 1.7 (JSON,
  XML).
- **Vulnerability matching**: OSV.dev by PURL, NVD by CPE or keyword, with CVSS
  severity and the CISA KEV catalogue. In online scans, a lookup that failed or
  was not possible is reported as such, never as "no vulnerabilities".
- **License conflict detection**: flags known incompatible combinations, for
  example GPL-3.0 together with proprietary code.
- **Output formats**: terminal table, JSON, SARIF 2.1.0, HTML and an EU CRA
  readiness report.
- **Offline mode**: scans against a local database snapshot. An offline scan
  covers less than an online scan (see "Online and offline scans" under Usage).
- **Single binary**: the release workflow builds archives for Linux, macOS and
  Windows.
- **Exit codes for CI**: a non-zero exit code fails the build when findings at
  or above the severity threshold exist.

### Supported SBOM formats

| Standard  | Versions           | File types                        |
| --------- | ------------------ | --------------------------------- |
| SPDX      | 2.3                | `.spdx.json`, `.spdx` (tag-value) |
| CycloneDX | 1.4, 1.5, 1.6, 1.7 | `.cdx.json`, `.cdx.xml`           |

From each top-level CycloneDX component, bomscan reads the name, version, purl,
CPE, supplier, licenses and (JSON only) hashes. Nested components and
`metadata.component` are not read yet. Other fields, including the fields added
in CycloneDX 1.6 and 1.7, are ignored. In CycloneDX XML, license expressions
(`<expression>`, and `<expression-detailed>` added in 1.7) are not read yet, so
licenses written that way are reported as missing and are not checked for
conflicts. A CycloneDX file whose version is missing or not in the table is
parsed the same way and shown as "CycloneDX 1.4".

### Why bomscan

Most SCA tools are built for web applications and container ecosystems. Embedded
software has other gaps:

- **C/C++ supply chains are hard to see.** Conan and vcpkg have limited SBOM
  support, vendor binaries ship with no metadata, and most tools expect npm, pip
  or Maven dependency trees.
- **Air-gapped environments are common.** Factory build servers, automotive CI
  systems and classified environments cannot query a cloud API on every build.
- **Cost is a barrier.** Commercial tools with real embedded coverage are priced
  for large enterprises. bomscan is free and open source.

## Installation

The primary repository is
[vPierre/ndaal_public_bomscan on GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan).
[Pierre-Gronau-ndaal/shieldbom on GitHub](https://github.com/Pierre-Gronau-ndaal/shieldbom)
is a mirror. The GitLab releases are the canonical releases.

### From crates.io

This fork publishes the CLI on crates.io as `bomscan` and the library as
`bomscan-core`. `cargo install` builds the binary from source, so you need a
Rust toolchain and a C compiler:

```bash
cargo install bomscan --locked
```

The upstream project publishes its CLI on crates.io as `shieldbom`. That package
is built from the upstream repository, not from this fork, so its version and
content can differ from this branch.

```bash
cargo install shieldbom --locked
```

`bomscan-server` is not published on crates.io. Build it from source.

### Prebuilt binaries

Each
[GitLab release](https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases) has
a raw binary `bomscan-<version>-<target>` for each target listed under
Compatibility, with the suffix `.exe` on Windows. Each binary has five checksum
files: `.sha-256`, `.sha-512`, `.sha3-512`, `.blake3-512` and `.shake256-512`.
The file `bomscan-<version>-SHA256SUMS.txt` lists the SHA-256 checksums of all
binaries of the release.

Download the binary for your target and the checksum list, verify the binary and
run it:

```bash
version=0.3.9
target=x86_64-unknown-linux-musl
base="https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases/v${version}/downloads"
curl -fLO "${base}/bomscan-${version}-${target}"
curl -fLO "${base}/bomscan-${version}-SHA256SUMS.txt"
grep " bomscan-${version}-${target}\$" "bomscan-${version}-SHA256SUMS.txt" | sha256sum -c -
chmod +x "bomscan-${version}-${target}"
"./bomscan-${version}-${target}" --version
```

On macOS, use `shasum -a 256 -c -` instead of `sha256sum -c -`. Continue only if
the check prints `OK`. The release tooling and the cumulative checksum file
`release/SHA256SUMS` are described in [release/README.md](release/README.md).

The GitHub mirror still has the workflow `.github/workflows/release.yml`. It
builds tar and zip archives for four targets when a `v*` tag is pushed and
publishes them without checksums or signatures. Use the GitLab release instead.

### `cargo binstall`

[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) downloads the
prebuilt binary for your host target from the GitLab release. If no binary
matches the host target, it builds from source:

```bash
cargo binstall bomscan
```

`cargo binstall` does not check the checksum files. To verify the binary, use
the steps under Prebuilt binaries.

### Build from source

Prerequisites:

- Git.
- A Rust toolchain with Cargo. CI builds with the current stable toolchain; the
  workspace does not declare a minimum supported Rust version.
- A C compiler. The bundled SQLite and the `ring` TLS provider compile C code.

```bash
git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
cd ndaal_public_bomscan
cargo build --release --locked -p bomscan
./target/release/bomscan --version
```

The binary is `target/release/bomscan`. To copy it into `$HOME/.cargo/bin`, run
this command from the same directory:

```bash
cargo install --locked --path crates/bomscan-cli
```

### Self-update

`bomscan` 0.3.7 and later can replace itself with the newest stable GitLab
release. Version 0.3.6 and older cannot update themselves: install the new
version once with one of the methods above.

```bash
bomscan --check-update   # report whether a newer release exists, then exit
bomscan --self-update    # download, verify and install it, then exit
```

Both flags act, print one line and exit; a command given with them does not run.
Do not use them together (exit code 2).

| Exit code | Meaning                                                                         |
| --------- | ------------------------------------------------------------------------------- |
| 0         | Up to date, update installed, or update host unreachable (nothing was changed). |
| 1         | `--self-update` failed; the installed binary was not changed.                   |
| 3         | `--self-update` is turned off by policy.                                        |
| 10        | `--check-update`: a newer release is available.                                 |

A network error never fails `--check-update`: it reports that the update host
was unreachable and exits with 0.

`--self-update` downloads the binary for the target of the running executable.
Only the targets under Compatibility have a release binary. A binary built for
another target, for example by `cargo install` on Linux (`-linux-gnu`) or
Windows (`-windows-msvc`), cannot update itself and exits with 1. Install a
release binary instead, or update it with `cargo install bomscan --locked`.

**Trust model.** The download replaces the executable only after its SHA-256
matches the line for its exact file name in `bomscan-<version>-SHA256SUMS.txt`
of the same release. This proves integrity, not authenticity: whoever can change
the release can also change its checksum file. The release is not signed.

To turn self-update off, for example in a package-managed or locked-down
installation, pass `--no-self-update` or set `BOMSCAN_NO_SELF_UPDATE=1` (`1`,
`true`, `yes` and `on` are true). `--check-update` stays available. All update
options are in [REFERENCE.md](REFERENCE.md).

## Quickstart

Validate and scan the example SBOM that ships with the repository. Run these
commands from the repository root after the build:

```bash
./target/release/bomscan validate examples/smart-gateway-firmware.spdx.json
./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json
```

The scan queries OSV.dev, NVD and the CISA KEV catalogue, so it needs network
access. For a step-by-step first run, see [QUICKSTART.md](QUICKSTART.md).

Example output, abridged:

```text
$ bomscan scan examples/smart-gateway-firmware.spdx.json

bomscan Scan Results
File: examples/smart-gateway-firmware.spdx.json
Format: SPDX 2.3 (JSON)
Components: 9

  15 Critical  43 High  44 Medium  7 Low
  21 of the 114 findings are unconfirmed (it could not be confirmed from NVD's data whether this version is affected); check whether they apply.

Vulnerabilities
--------------------------------------------------------------------------------
  [LOW] CVE-2025-46394 busybox @ 1.36.0
    In tar in BusyBox through 1.37.0, a TAR archive can have filenames hidden from a listing through the...
  [MEDIUM] CVE-2025-60876 busybox @ 1.36.0
    BusyBox wget thru 1.3.7 accepted raw CR (0x0D)/LF (0x0A) and other C0 control bytes in the HTTP requ...
  ...

License Issues
--------------------------------------------------------------------------------
  [Copyleft] busybox @ 1.36.0 - Copyleft license 'GPL-2.0-only' detected
             - may conflict with proprietary distribution
```

This scan reported 114 findings in November 2026: the 109 counted above plus 5
with no severity score. The counts change as the databases are updated. Three of
the nine components (`freertos`, `lwip`, `cjson`) have no CPE in this SBOM, so
their 32 findings come from keyword search. For 21 of them NVD has not analysed
which products and versions are affected, so they are marked unconfirmed. A
manual check of these 21 in November 2026 found that 6 applied, 12 were about
other products or other versions, and 3 could not be decided from the
description.

## Usage

### `scan`: analyze an SBOM for vulnerabilities and license issues

```bash
# Basic scan (table output, severity >= medium)
bomscan scan product.spdx.json

# JSON output for CI pipelines
bomscan scan product.spdx.json --format json

# SARIF output for GitHub Code Scanning / IDE integration
bomscan scan product.cdx.xml --format sarif > results.sarif

# Only fail on critical/high severity
bomscan scan product.cdx.json --severity high

# Also query NVD for every component
bomscan scan product.cdx.json --nvd

# Write an SVG badge after the scan
bomscan scan product.cdx.json --badge bomscan-badge.svg
```

`--severity` accepts `critical`, `high`, `medium` (default), `low` and `none`.

### `validate`: check SBOM format and completeness

```bash
bomscan validate vendor-sbom.cdx.json
```

### `db`: manage the local vulnerability database

```bash
# Download or update the local database
bomscan db update

# Show database status
bomscan db info

# Copy the database to a file for an air-gapped host, and load it there
bomscan db export vuln-snapshot.db
bomscan db import vuln-snapshot.db
```

### `init`: generate a CI configuration

```bash
bomscan init --ci github
```

`init` writes `.github/workflows/bomscan.yml` (`--ci github`, the default) or
`gitlab-bomscan.yml` (`--ci gitlab`), and always `bomscan.toml`. `--ci none`
writes only `bomscan.toml`. Existing files are kept unless you add `--force`.
The current CLI does not read `bomscan.toml`.

### Exit codes

| Code | Meaning                                                                                                                            |
| ---- | ---------------------------------------------------------------------------------------------------------------------------------- |
| 0    | No issues found above the severity threshold                                                                                       |
| 1    | Vulnerabilities or license conflicts detected                                                                                      |
| 2    | Input error (malformed SBOM, missing file), or scan incomplete (one or more vulnerability lookups failed); takes precedence over 1 |

`--check-update` and `--self-update` have their own exit codes; see Self-update.

### Output formats

- **Table** (default): a human-readable summary in the terminal with severity
  counts and affected components.
- **JSON** (`--format json`): a structured report for downstream tooling and
  dashboards.
- **SARIF** (`--format sarif`): SARIF 2.1.0 for GitHub Code Scanning, VS Code
  and other SARIF tools.
- **HTML** (`--format html`): a standalone report to share.
- **CRA** (`--format cra`): an HTML report mapped to EU CRA Annex I (see below).

### Where each component is looked up

- **PURL that [OSV.dev](https://osv.dev/) has data for**: OSV.dev. This covers
  language ecosystems (`pkg:cargo`, `pkg:npm`, `pkg:pypi`, `pkg:maven`,
  `pkg:golang`, `pkg:nuget`, `pkg:gem`, `pkg:composer`, `pkg:hex`, `pkg:pub`,
  `pkg:cran`, `pkg:swift`, `pkg:hackage`, `pkg:bitnami`) and the distributions
  `pkg:deb/debian`, `pkg:deb/ubuntu`, `pkg:rpm/redhat`, `pkg:rpm/rocky-linux`
  and `pkg:rpm/suse`. OSV.dev indexes Debian and Ubuntu by *source* package
  (`openssl`, `zlib`), not by binary package (`libssl3`, `zlib1g`). When a
  `pkg:deb` PURL has an `upstream` qualifier (as Syft emits), OSV.dev is asked
  for that source package. Without one, the source package is unknown, so the
  component is also looked up in NVD, and findings for binary packages can still
  be missed. When such a component has no findings, it is reported as unverified
  and the CRA report does not issue `PASS` for the vulnerability item (the exit
  code is not affected). The `distro` qualifier is not sent to OSV.dev, so
  results cover every release of the distribution, and some can already be fixed
  in the release you ship.
- **Everything else**: [NVD](https://nvd.nist.gov/), by CPE when the SBOM has
  one, otherwise by keyword. This includes `pkg:deb` PURLs without an `upstream`
  qualifier (in addition to OSV.dev), components with no PURL, `pkg:generic`
  (common in embedded SBOMs), `pkg:github`, `pkg:conan`, `pkg:apk` and other
  distributions such as OpenWrt, Raspbian, CentOS or Fedora. Keyword matches are
  imprecise: they can include false positives and can miss vulnerabilities. A
  keyword match is marked unconfirmed when NVD has no product or version data
  for the CVE, or when NVD lists it only for a similarly named product (for
  example `openssl.js` or `openssl-feedstock`). Unconfirmed findings still count
  toward the exit code. Add CPEs to your SBOM for better results.
- `--nvd` queries NVD for every component in addition to OSV.dev.

NVD is rate-limited: about 6.5 seconds per component without an API key. Set
`BOMSCAN_NVD_API_KEY`
([request a key](https://nvd.nist.gov/developers/request-an-api-key)) to make
NVD lookups roughly ten times faster.

### Online and offline scans

**In online scans, a failed lookup is never reported as "no vulnerabilities".**
If a lookup fails (network error, rate limit, API error, result set too large to
read completely) or a component cannot be queried, the scan is marked
`SCAN INCOMPLETE` in every output format. The affected components are listed
(the first 50 in reports, the first 10 on stderr, with a count of the rest), the
exit code is 2, and the CRA report does not issue `PASS` for the vulnerability
item. In SARIF this is reported as `invocations[].executionSuccessful: false`
with a notification for each listed failed lookup.

This does not apply to `--offline`. An offline scan only knows what is in the
local database snapshot, does not consult the CISA KEV catalogue, and does not
flag components the snapshot has no data for. Offline HTML and CRA reports and
the badge say so instead of showing a clean result. Treat a clean offline result
as "nothing found in the snapshot", not as a complete scan.

`bomscan db update` fills `~/.bomscan/vuln.db` from OSV.dev with a fixed list of
seed packages. It is not a full copy of OSV.dev or NVD. If a package cannot be
fetched completely, the update lists it, exits with code 2 and keeps the date of
the last complete update. An offline scan refuses a database that is 30 days old
or older unless you pass `--allow-stale`.

```bash
bomscan db update
bomscan scan --offline product.spdx.json
```

### EU Cyber Resilience Act report

The
[EU Cyber Resilience Act (Regulation 2024/2847)](https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng)
entered into force on 10 December 2024. The Article 14 obligation to report
actively exploited vulnerabilities and severe incidents applies from **11
September 2026**. The main manufacturer obligations apply from **11 December
2027**.

The regulation requires manufacturers to identify and document vulnerabilities
and components of products with digital elements, including by drawing up an
SBOM (Annex I, Part II). bomscan helps with part of this work: SBOM-based
vulnerability identification and component documentation. Full CRA compliance
involves more obligations than any single tool can address.

`--format cra` renders an HTML report that maps the SBOM analysis onto CRA Annex
I references, with a checklist and the evidence behind each status:

```bash
bomscan scan sbom.spdx.json --format cra \
  --product-name "Smart Gateway" \
  --product-version "2.4.1" \
  --manufacturer "Acme Industrial GmbH" \
  --support-period "5 years from 2026-01-01" \
  --update-mechanism "Signed OTA updates over HTTPS" \
  > cra-report.html
```

The CRA options are optional. If `--product-name`, `--product-version` or
`--manufacturer` is missing, the CLI warns you and the report carries a **DRAFT
— NOT FOR COMPLIANCE USE** banner. A report without product identification
cannot serve as technical documentation under Annex VII.

**This report is an input to your compliance work, not a conformity
assessment.** Conformity assessment is a legal procedure under Article 32 and
Annex VIII, carried out by the manufacturer or a notified body, not by a tool.
The report states this on its face.

| Status   | Meaning                                                          |
| -------- | ---------------------------------------------------------------- |
| `PASS`   | Determinable from the SBOM and satisfied                         |
| `FAIL`   | Determinable from the SBOM and not satisfied                     |
| `REVIEW` | Findings exist that this tool cannot adjudicate; you decide      |
| `N/A`    | Not determinable from an SBOM; requires manufacturer attestation |

- **Severity is not exploitability.** Annex I, Part I, point (2)(a) concerns
  *known exploitable* vulnerabilities. In an online scan, `PASS` is issued only
  when no known vulnerabilities were found and every lookup succeeded. An entry
  in the
  [CISA KEV catalogue](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
  is a `FAIL`; other findings, and any incomplete scan, are `REVIEW`. With
  `--offline` this item is always `REVIEW`.
- **Running a scan is not a process.** "Vulnerability handling process in place"
  is always `N/A`. Annex I, Part II requires remediation without delay and
  regular testing, which no single scan demonstrates.

### Check your own scanner

A scan that says "0 vulnerabilities" may not have been able to look anything up.
The SBOMs in
[`crates/bomscan-cli/tests/fixtures/known-answer/`](crates/bomscan-cli/tests/fixtures/known-answer/)
contain components with known vulnerabilities, for example
`pkg:generic/openssl@3.0.8`, which is affected by CVE-2023-2650. Run them
through any scanner you use. If a known CVE does not appear and there is no
warning, the scanner cannot see that kind of component.

### Limitations

- No binary or firmware SBOM generation.
- Versions are compared as semver, with OpenSSL-style letter suffixes (`1.0.1g`)
  handled. Four-part (`1.2.3.4`) and date-based versions are not compared
  correctly.
- License conflict rules are a built-in set; custom policies are not supported.
- CRA report metadata is passed per invocation; there is no stored product
  profile.
- `scan --db <path>` is accepted but not used yet: scans always use
  `~/.bomscan/vuln.db`.
- An offline scan without a local database stops with an error and exit code 1,
  the same code as for findings. `bomscan db info` shows whether the database
  exists.

## Supported GUI languages

bomscan has no graphical user interface: it is a command-line tool and an HTTP
API, both in English, and the HTML and CRA reports are generated in English.
This section is intentionally empty.

## Configuration

| Setting                  | Type                 | Default                     | Purpose                                               |
| ------------------------ | -------------------- | --------------------------- | ----------------------------------------------------- |
| `BOMSCAN_NVD_API_KEY`    | environment variable | not set                     | NVD API key; raises the NVD rate limit                |
| `BOMSCAN_API_KEY`        | environment variable | not set                     | API key for `scan --sync` (or `--api-key`)            |
| `BOMSCAN_SERVER_URL`     | environment variable | `https://api.shieldbom.com` | Server for `scan --sync` (or `--server`)              |
| `~/.bomscan/vuln.db`     | file                 | created by `db update`      | Local vulnerability database for `--offline`          |
| `BOMSCAN_NO_SELF_UPDATE` | environment variable | not set                     | `1` turns `--self-update` off (or `--no-self-update`) |

For all settings and flags, see [REFERENCE.md](REFERENCE.md) and the
[Administrator Guide](documentation/Administrator_Guide.md).

## Security

- An online scan sends component identifiers (PURL, CPE, or name and version) to
  `api.osv.dev` and `services.nvd.nist.gov`, and downloads the CISA KEV
  catalogue from `www.cisa.gov`. Use `--offline` when the SBOM content must not
  leave the host.
- `scan --sync` uploads the scan results to the server in `--server`
  (`https://api.shieldbom.com` by default). Without `--sync`, nothing is
  uploaded.
- `init`, `--badge`, `db export` and `db import` write only inside the target
  directory: a `..` path or a symlink that points out of it is refused, not
  followed. `db import` replaces `~/.bomscan/vuln.db` atomically.
- `--check-update` and `--self-update` contact `gitlab.com` over HTTPS, and only
  when you pass one of them; `bomscan` never checks for updates on its own. A
  self-update is checked against the SHA-256 list of the same release, which is
  not a signature. See Self-update.
- The binaries use the mimalloc allocator in secure mode. CI and the release
  workflow check the Linux binaries for PIE, Full RELRO and NX with
  [`scripts/verify_elf_hardening.sh`](scripts/verify_elf_hardening.sh).
- Security advisories in CSAF 2.1 format are in [`csaf/`](csaf/).
- To report a vulnerability, see [SECURITY.md](SECURITY.md).

## Compatibility

The GitLab release has prebuilt binaries for these targets:

| OS      | Architecture | Target triple                |
| ------- | ------------ | ---------------------------- |
| Linux   | x86_64       | `x86_64-unknown-linux-musl`  |
| Linux   | arm64        | `aarch64-unknown-linux-musl` |
| macOS   | x86_64       | `x86_64-apple-darwin`        |
| macOS   | arm64        | `aarch64-apple-darwin`       |
| Windows | x86_64       | `x86_64-pc-windows-gnu`      |
| Windows | arm64        | `aarch64-pc-windows-gnullvm` |

The workflow `release.yml` on the GitHub mirror builds archives for
`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-musl`, `aarch64-apple-darwin`
and `x86_64-pc-windows-msvc`.

CI runs the test suite on `ubuntu-latest` only. Other targets build from source
wherever Rust and a C compiler are available, but they are not tested.

## Documentation

- [QUICKSTART.md](QUICKSTART.md): the first scan, step by step.
- [User Guide](documentation/User_Guide.md): scans, reports and CI use.
- [Administrator Guide](documentation/Administrator_Guide.md): installation, the
  database, the server and operations.
- [Troubleshooting Guide](documentation/Troubleshooting_Guide.md): common
  failures and their causes.
- [Developer Guide](documentation/Developer_Guide.md): architecture, tests and
  tools.
- [Architecture (arc42)](documentation/arc42/en/): the architecture
  documentation.
- [Code wiki](documentation/wiki/en/overview.md): where each part of the code
  lives and how the parts fit together; the
  [code map](documentation/wiki/en/codemap.md) goes directory by directory.
- [REFERENCE.md](REFERENCE.md): commands, flags, API endpoints and exit codes.
- [structure.md](structure.md): the repository layout.
- [CHANGELOG.md](CHANGELOG.md): changes per release.

## Development

```bash
cargo build --workspace
cargo test --workspace --all-targets
cargo fmt --check
cargo clippy -- -D warnings
```

These are the commands that CI runs.

The workspace has three crates: `crates/bomscan-core` (parsers, matching,
reports), `crates/bomscan-cli` (the `bomscan` binary) and
`crates/bomscan-server` (an HTTP API). Beyond the unit and integration tests,
the repository has property tests, fuzz targets, Kani proofs, Miri runs,
mutation testing, benchmarks, a Bruno API suite (`test/bruno`) and a Playwright
report suite (`test/playwright`). The fuzzers, Kani, Miri and mutation testing
run every night in `.github/workflows/deep-testing.yml`; the mutation score of
`bomscan-core` must be 90 % or more. The
[Developer Guide](documentation/Developer_Guide.md) explains how to run them.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) before you
open a pull request. [AUTHORS.md](AUTHORS.md) names the authors and
[MAINTAINERS.md](MAINTAINERS.md) the current maintainers. If you are not sure
whether a change fits the project, open an issue first.

### Roadmap

Work now goes into the accuracy of the lookups: fewer false positives and
misses, and making it visible when a lookup was not possible. Ideas that are
**not scheduled** and will be picked up only if users ask for them: Yocto and
Buildroot integration, binary-to-SBOM generation, CI/CD integrations and a web
dashboard. If one of these matters to you, open an issue.

## License

Licensed under the Apache License, Version 2.0 (`Apache-2.0`). See
[LICENSE](LICENSE).

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this project by you, as defined in the Apache-2.0 license,
shall be licensed under the same terms, without any additional terms or
conditions.
