# build_release_targets.sh

Cross-compile the bomscan CLI for the six release triples into release/.

## Overview

Builds the CLI binary `bomscan` (package `bomscan`, workspace member
crates/bomscan-cli) with
`cargo zigbuild -p bomscan --bin bomscan --release --locked --target <triple>`
and copies each result into the release directory under the cargo-binstall asset
name `bomscan-<version>-<triple>[.exe]`. The version is
`[workspace.package] version` of the root Cargo.toml.

The six triples: `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`,
`x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-gnu`,
`aarch64-pc-windows-gnullvm`. Name a subset as arguments to build only those.

The release profile (fat LTO, `panic = "abort"`, overflow checks) and the
per-target ELF hardening flags in .cargo/config.toml are used as they are;
mimalloc stays in secure mode. Nothing here changes them.

Self-skip versus failure (a binary is never faked):

- Apple triples fall back to plain `cargo build` when zigbuild cannot drive the
  Apple SDK.
- A Linux or Windows triple is SKIPPED when cargo-zigbuild is absent.
- A triple whose toolchain is present but which fails to compile is a FAILURE.
- aarch64 Windows (gnullvm) needs `-C link-arg=-lunwind`; it is added to
  RUSTFLAGS when that is set (cargo then ignores the per-target variable),
  otherwise to `CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_RUSTFLAGS`.
- For the Windows triples zig's clang reports mimalloc's `__DATE__` / `__TIME__`
  use as an error (`-Werror,-Wdate-time`). The script adds
  `-Wno-error=date-time` to the per-target `CFLAGS_<triple>` that cc-rs reads,
  so the warning stays visible but no longer stops the build.

Options:

- `-h`, `--help`, `-V`, `--version`, `-v`, `--verbose`, `-q`, `--quiet`,
  `-l FILE`, `--log FILE`, `--no-emoji`: the canonical ndaal options.
- `--dry-run`: print the build plan and exit; nothing is built.
- `--out-dir DIR`: write the binaries to DIR (default: `release/`).

Exit status:

- 0: every selected triple was built or skipped, and at least one built.
- 1: a triple failed to build, or nothing was built.
- 2: cargo is missing, or a `-l`/`--log` path guard failed.
- 64: usage error (unknown option or triple).

Example:

```bash
bash release/build_release_targets.sh
bash release/build_release_targets.sh aarch64-apple-darwin x86_64-unknown-linux-musl
bash release/build_release_targets.sh --dry-run
```

## Index

- [`workspace_version`](#workspace_version)
- [`asset_name`](#asset_name)
- [`join_words`](#join_words)
- [`ensure_target`](#ensure_target)
- [`zigbuild_cross`](#zigbuild_cross)
- [`build_target`](#build_target)
- [`collect_artifact`](#collect_artifact)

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

### `ensure_target`

Install the rustup target when it is missing (best effort).

#### Arguments

- **$1** (string): The target triple.

### `zigbuild_cross`

Run `cargo zigbuild` for one cross triple.

#### Arguments

- **$1** (string): The target triple.

#### Exit codes

- The exit status of cargo.

### `build_target`

Build one triple.

#### Arguments

- **$1** (string): The target triple.

#### Exit codes

- **0**: Built.
- **1**: The build failed.
- **2**: Skipped: cargo-zigbuild is absent for a non-Apple triple.

### `collect_artifact`

Copy the built binary into the output directory under its asset name.

#### Arguments

- **$1** (string): The target triple.
- **$2** (string): The release version.

#### Exit codes

- **0**: Copied.
- **1**: The build output is missing.
