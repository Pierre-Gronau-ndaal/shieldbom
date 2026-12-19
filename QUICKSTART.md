# bomscan quickstart

This guide builds bomscan from source and runs a first check and a first scan on
the example SBOM that ships with the repository.

## Prerequisites

- Git.
- A Rust toolchain with Cargo. CI uses the current stable toolchain. The
  workspace does not declare a minimum supported Rust version.
- A C compiler. The bundled SQLite and the `ring` TLS provider compile C code.
- Network access to GitLab and crates.io for the build.
- Network access to `api.osv.dev`, `services.nvd.nist.gov` and `www.cisa.gov`
  for an online scan.

You do not need administrator rights for these steps.

## Installation

1. Clone the repository and go into it:

   ```bash
   git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
   cd ndaal_public_bomscan
   ```

2. Build the `bomscan` binary:

   ```bash
   cargo build --release --locked -p bomscan
   ```

   The build writes the binary to `target/release/bomscan`.

### Other installation methods

The first steps use the example SBOM in the cloned repository, so clone it also
when you use one of these methods. Then run `bomscan` instead of
`./target/release/bomscan`.

- Install from crates.io. Cargo builds the binary from source:

  ```bash
  cargo install bomscan --locked
  ```

- Install the prebuilt binary from the
  [GitLab release](https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases)
  with [cargo-binstall](https://github.com/cargo-bins/cargo-binstall):

  ```bash
  cargo binstall bomscan
  ```

- Download the prebuilt binary from the GitLab release and verify it against
  `bomscan-0.3.9-SHA256SUMS.txt` with `sha256sum -c` (Linux) or
  `shasum -a 256 -c` (macOS). The README section Installation shows the
  commands.

## Verify the installation

Show the version:

```bash
./target/release/bomscan --version
```

The command prints the name and the version, for example `bomscan 0.3.9`.

## First steps

1. Check the example SBOM. This step does not use the network:

   ```bash
   ./target/release/bomscan validate examples/smart-gateway-firmware.spdx.json
   ```

   The command prints `Valid SPDX 2.3 (JSON) with 9 components`.

2. Scan the example SBOM. This step uses the network:

   ```bash
   ./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json
   ```

   The command shows the vulnerabilities and license issues in a table. The
   example contains components with known vulnerabilities, so the command ends
   with exit code 1. Exit code 2 means a lookup failed and the scan is
   incomplete.

3. Write the result as JSON to a file:

   ```bash
   ./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json --format json > scan.json
   ```

## Configuration

Without an NVD API key, NVD lookups take about 6.5 seconds for each component.
To make them faster, set your key before the scan:

```bash
export BOMSCAN_NVD_API_KEY="<your-nvd-api-key>"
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

To remove the software, delete the cloned `ndaal_public_bomscan` directory. If
you installed with `cargo install` or `cargo binstall`, also run
`cargo uninstall bomscan`.

`bomscan db update` writes the local vulnerability database to
`~/.bomscan/vuln.db`. Deleting the clone does not remove this file.

> **NOTICE:** The next command deletes the local vulnerability database. You
> cannot do offline scans until you run `bomscan db update` or
> `bomscan db import` again.

```bash
rm -r ~/.bomscan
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
  where to get a key for `BOMSCAN_NVD_API_KEY`.
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog):
  the catalogue that the scan downloads.
- [README.md](README.md), [REFERENCE.md](REFERENCE.md),
  [User Guide](documentation/User_Guide.md),
  [Administrator Guide](documentation/Administrator_Guide.md) and
  [Troubleshooting Guide](documentation/Troubleshooting_Guide.md): the related
  bomscan documents.
