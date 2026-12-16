# ShieldBOM quickstart

This guide builds ShieldBOM from source and runs a first check and a first scan
on the example SBOM that ships with the repository.

## Prerequisites

- Git.
- A Rust toolchain with Cargo. CI uses the current stable toolchain. The
  workspace does not declare a minimum supported Rust version.
- A C compiler. The bundled SQLite and the `ring` TLS provider compile C code.
- Network access to GitHub and crates.io for the build.
- Network access to `api.osv.dev`, `services.nvd.nist.gov` and `www.cisa.gov`
  for an online scan.

You do not need administrator rights for these steps.

## Installation

1. Clone the repository and go into it:

   ```bash
   git clone https://github.com/Pierre-Gronau-ndaal/shieldbom.git
   cd shieldbom
   ```

2. Build the `shieldbom` binary:

   ```bash
   cargo build --release --locked -p shieldbom
   ```

   The build writes the binary to `target/release/shieldbom`.

## Verify the installation

Show the version:

```bash
./target/release/shieldbom --version
```

The command prints the name and the version, for example `shieldbom 0.3.5`.

## First steps

1. Check the example SBOM. This step does not use the network:

   ```bash
   ./target/release/shieldbom validate examples/smart-gateway-firmware.spdx.json
   ```

   The command prints `Valid SPDX 2.3 (JSON) with 9 components`.

2. Scan the example SBOM. This step uses the network:

   ```bash
   ./target/release/shieldbom scan examples/smart-gateway-firmware.spdx.json
   ```

   The command shows the vulnerabilities and license issues in a table. The
   example contains components with known vulnerabilities, so the command ends
   with exit code 1. Exit code 2 means a lookup failed and the scan is
   incomplete.

3. Write the result as JSON to a file:

   ```bash
   ./target/release/shieldbom scan examples/smart-gateway-firmware.spdx.json --format json > scan.json
   ```

## Configuration

Without an NVD API key, NVD lookups take about 6.5 seconds for each component.
To make them faster, set your key before the scan:

```bash
export SHIELDBOM_NVD_API_KEY="<your-nvd-api-key>"
```

Replace `<your-nvd-api-key>` with the key that NVD sent to you.

## Next steps

- [README.md](README.md): features, output formats and offline scans.
- [User Guide](documentation/User_Guide.md): scans, reports and CI use.
- [Administrator Guide](documentation/Administrator_Guide.md): installation, the
  database and the server.
- [Troubleshooting Guide](documentation/Troubleshooting_Guide.md): common
  failures.
- [REFERENCE.md](REFERENCE.md): all commands, flags and exit codes.

## Uninstall

To remove the software, delete the cloned `shieldbom` directory.

`shieldbom db update` writes the local vulnerability database to
`~/.shieldbom/vuln.db`. Deleting the clone does not remove this file.

> **NOTICE:** The next command deletes the local vulnerability database. You
> cannot do offline scans until you run `shieldbom db update` or
> `shieldbom db import` again.

```bash
rm -r ~/.shieldbom
```

## References

- [Install Rust](https://www.rust-lang.org/tools/install): the official Rust and
  Cargo installation guide.
- [cargo build](https://doc.rust-lang.org/cargo/commands/cargo-build.html): the
  Cargo command reference for the build step.
- [Git documentation](https://git-scm.com/doc): the reference for `git clone`.
- [SPDX 2.3 specification](https://spdx.github.io/spdx-spec/v2.3/): the format
  of the example SBOM.
- [OSV.dev API](https://google.github.io/osv.dev/api/): the vulnerability API
  that the scan queries.
- [NVD CVE API 2.0](https://nvd.nist.gov/developers/vulnerabilities): the NVD
  API that the scan queries.
- [NVD API key request](https://nvd.nist.gov/developers/request-an-api-key):
  where to get a key for `SHIELDBOM_NVD_API_KEY`.
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog):
  the catalogue that the scan downloads.
- [README.md](README.md), [REFERENCE.md](REFERENCE.md),
  [User Guide](documentation/User_Guide.md),
  [Administrator Guide](documentation/Administrator_Guide.md) and
  [Troubleshooting Guide](documentation/Troubleshooting_Guide.md): the related
  ShieldBOM documents.
