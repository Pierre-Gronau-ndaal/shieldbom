# verify_release_artifacts.sh

Check the bomscan release assets against the binstall naming contract and
SHA256SUMS.

## Overview

Release gate for the CLI binary `bomscan`. For the version in the root
Cargo.toml (`[workspace.package] version`) every one of the six release triples
must be:

1. present under the release directory as `bomscan-<version>-<triple>`, with
   `.exe` on the two Windows triples (the cargo-binstall asset name
   `{name}-{version}-{target}{binary-ext}`, `pkg-fmt = "bin"`),
2. listed by that exact name in the cumulative `SHA256SUMS`,
3. checksum-equal to its listed SHA-256, and
4. accompanied by its five sidecars (`.sha-256`, `.sha-512`, `.sha3-512`,
   `.blake3-512`, `.shake256-512`), each naming the binary, with the `.sha-256`
   sidecar equal to the file's SHA-256.

The six triples are `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`,
`x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-gnu` and
`aarch64-pc-windows-gnullvm`. `bomscan --self-update` and cargo-binstall both
depend on these exact names and checksums.

When no binary of the version is staged the run is not a release context: the
script says so and exits 0. When some are staged, any missing, unlisted or
mismatched asset fails the run.

Options:

- `-h`, `--help`, `-V`, `--version`, `-v`, `--verbose`, `-q`, `--quiet`,
  `-l FILE`, `--log FILE`, `--no-emoji`: the canonical ndaal options.
- `--dir DIR`: the release directory (default: `release/` of the repository).
- `--release-version VERSION`: check this version instead of the one in
  Cargo.toml.

Exit status:

- 0: all six assets pass, or none is staged.
- 1: at least one asset is missing, unlisted or mismatched.
- 2: no SHA-256 tool, or a `-l`/`--log` path guard failed.
- 64: usage error.

Example:

```bash
bash release/verify_release_artifacts.sh
bash release/verify_release_artifacts.sh --dir /tmp/rel --release-version 0.3.6
```

## Index

- [`workspace_version`](#workspace_version)
- [`asset_name`](#asset_name)
- [`join_words`](#join_words)
- [`sha256_of`](#sha256_of)
- [`listed_sha256`](#listed_sha256)
- [`check_sidecars`](#check_sidecars)

### `workspace_version`

Print the release version: `version` of `[workspace.package]`.

#### Arguments

- **$1** (string): Path to the root Cargo.toml.

#### Output on stdout

- The version, or nothing when the key is absent.

### `asset_name`

Print the release asset name of one triple.

#### Arguments

- **$1** (string): The release version.
- **$2** (string): The target triple.

#### Output on stdout

- `bomscan-<version>-<triple>`, plus `.exe` on Windows.

### `join_words`

Print the arguments separated by single spaces (IFS is not a space here).

#### Arguments

- **...** (string): The words.

#### Output on stdout

- The joined words, without a newline.

### `sha256_of`

Print the SHA-256 of a file, hex only.

#### Arguments

- **$1** (string): Path to the file.

#### Output on stdout

- 64 lower-case hex characters.

### `listed_sha256`

Print the SHA-256 listed for an exact asset name.

#### Arguments

- **$1** (string): Path to a SHA256SUMS file.
- **$2** (string): The asset name.

#### Output on stdout

- The listed hex digest, or nothing. A `*name` (binary mode) entry counts as
  `name`.

### `check_sidecars`

Check the five sidecars of one asset.

#### Arguments

- **$1** (string): Path to the asset.

#### Exit codes

- **0**: All five sidecars exist, name the asset, and `.sha-256` matches.
- **1**: A sidecar is missing, names another file or does not match.

#### Output on stdout

- One line per problem.
