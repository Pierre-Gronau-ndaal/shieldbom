# create_release_on_crates.io.sh

Publish bomscan-core and then bomscan to crates.io from a git-free staging copy.

## Overview

Publishes the two public crates of the workspace in dependency order:
`bomscan-core` (crates/bomscan-core) first, then `bomscan` (crates/bomscan-cli).
`bomscan-server` has `publish = false` and is never published. The version is
`[workspace.package] version` of the root Cargo.toml;
`[workspace.dependencies] bomscan-core` must carry the same version, or the run
stops before anything is uploaded.

Why a staging copy: this repository's automation sets `.git/HEAD` to the invalid
ref `refs/heads/.invalid`. `cargo build` does not care, but `cargo package` and
`cargo publish` stamp VCS information through libgit2, which cannot resolve that
HEAD and aborts. The script therefore copies the publish set into a temporary
directory with no `.git`, keeping the workspace layout (the crates'
`readme = "../../README.md"` resolves from the crate directory):

- root: Cargo.toml, Cargo.lock, README.md, LICENSE, NOTICE, CHANGELOG.md and
  .cargo/config.toml (the ELF hardening flags of the verify build);
- crates/bomscan-core, crates/bomscan-cli and crates/bomscan-server (the last
  only to keep the workspace and Cargo.lock valid), each without its target
  directory and without the nested fuzz, hfuzz and afl workspaces.

cargo finds no VCS there, so `--allow-dirty` is only belt and braces; `--locked`
uses the copied Cargo.lock. The verify builds reuse `target/release-staging` of
the repository unless CARGO_TARGET_DIR is set.

Steps:

1. Refuse unless `--confirm` (or `--yes`) or `--dry-run` is given: a crates.io
   upload cannot be undone.
2. Ask the crates.io API whether each crate's version is already published
   (User-Agent `bomscan-release-script`); published crates are skipped, so a
   re-run after a partial publish finishes the job.
3. Real run only: require a registry token and pass the advisory gate
   (`cargo deny check advisories` and `cargo audit`).
4. `--dry-run`: one multi-package
   `cargo publish -p bomscan-core -p bomscan --dry-run --locked` (cargo 1.90 or
   newer), which verifies `bomscan` against the locally packaged `bomscan-core`,
   so the dry-run works before `bomscan-core` exists on crates.io. Nothing is
   uploaded.
5. Real run: `cargo publish -p bomscan-core --locked`, then poll the crates.io
   sparse index until `bomscan-core <version>` is visible (bounded by
   CRATES_POLL_TIMEOUT), then `cargo publish -p bomscan --locked`.

Options:

- `-h`, `--help`, `-V`, `--version`, `-v`, `--verbose`, `-q`, `--quiet`,
  `-l FILE`, `--log FILE`, `--no-emoji`: the canonical ndaal options.
- `--dry-run`: package and verify both crates; upload nothing.
- `--confirm`, `--yes`: publish for real.

Environment:

- `CARGO_REGISTRY_TOKEN`: crates.io token (else `cargo login` credentials).
- `CRATES_DRY_RUN=1`: same as `--dry-run`.
- `CRATES_POLL_TIMEOUT` (default 600) and `CRATES_POLL_INTERVAL` (default 15):
  seconds to wait for `bomscan-core` in the index.
- `BOMSCAN_ALLOW_MISSING_SECURITY_TOOLS=1`: publish although cargo-deny or
  cargo-audit is not installed (not recommended).

Exit status:

- 0: published, verified (dry-run), or nothing left to publish.
- 1: a check, the advisory gate, packaging or the upload failed.
- 2: cargo or curl is missing, or a `-l`/`--log` path guard failed.
- 3: refused: neither `--confirm` nor `--dry-run` was given.
- 64: usage error.

Example:

```bash
bash release/create_release_on_crates.io.sh --dry-run
bash release/create_release_on_crates.io.sh --confirm
```

## Index

- [`workspace_version`](#workspace_version)
- [`asset_name`](#asset_name)
- [`join_words`](#join_words)
- [`core_dependency_version`](#core_dependency_version)
- [`crate_published`](#crate_published)
- [`index_has_version`](#index_has_version)
- [`wait_for_index`](#wait_for_index)
- [`stage_crate`](#stage_crate)
- [`stage_workspace`](#stage_workspace)
- [`run_advisory_gate`](#run_advisory_gate)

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

### `core_dependency_version`

Print the version `[workspace.dependencies] bomscan-core` asks for.

#### Arguments

- **$1** (string): Path to the root Cargo.toml.

#### Output on stdout

- The version, or nothing.

### `crate_published`

Ask the crates.io API whether a crate version is published.

#### Arguments

- **$1** (string): The crate name.
- **$2** (string): The version.

#### Exit codes

- **0**: Published (HTTP 200).
- **1**: Not published (HTTP 404).
- **2**: Unknown: no curl, no network, or another HTTP status.

### `index_has_version`

Ask the crates.io sparse index whether a crate version is visible to cargo.

#### Arguments

- **$1** (string): The crate name (four characters or longer).
- **$2** (string): The version.

#### Exit codes

- **0**: The version is in the index.
- **1**: It is not (yet), or the index could not be read.

### `wait_for_index`

Wait until a crate version is in the sparse index, within a time limit.

#### Arguments

- **$1** (string): The crate name.
- **$2** (string): The version.

#### Exit codes

- **0**: Visible.
- **1**: Not visible within CRATES_POLL_TIMEOUT seconds.

### `stage_crate`

Copy one crate directory into the staging tree, without build output and fuzz
workspaces.

#### Arguments

- **$1** (string): The crate directory relative to the repository (crates/NAME).
- **$2** (string): The staging root.

### `stage_workspace`

Build the git-free staging copy of the publish set.

#### Arguments

- **$1** (string): The staging root (an empty directory outside any git work
  tree).

#### Exit codes

- **0**: Staged.
- **1**: A required file is missing.

### `run_advisory_gate`

Run the advisory gate that must pass before a real upload.

#### Exit codes

- **0**: cargo-deny and cargo-audit passed (or are absent and
  BOMSCAN_ALLOW_MISSING_SECURITY_TOOLS=1).
- **1**: Never returned: a failure exits the script with status 1.
