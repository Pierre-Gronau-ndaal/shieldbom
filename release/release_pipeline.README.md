# release_pipeline.sh

Release orchestrator for bomscan: preflight, build, sidecars, verify, publish,
summary.

## Overview

Runs the release of the bomscan workspace stage by stage. Each stage writes its
own log under `release/logs/<ISO-8601-UTC>/` (gitignored), and the run ends with
a `SUMMARY.md` there.

| #   | Stage          | Runner                                                                                                | Switch                  |
| --- | -------------- | ----------------------------------------------------------------------------------------------------- | ----------------------- |
| 1   | preflight      | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`                                         | `RP_SKIP_PREFLIGHT=1`   |
| 2   | build          | `release/build_release_targets.sh`                                                                    | `RP_SKIP_BUILD=1`       |
| 3   | sidecars       | inline: five sidecars per binary, `bomscan-<version>-SHA256SUMS.txt`, cumulative `release/SHA256SUMS` | `RP_SKIP_SIDECARS=1`    |
| 4   | verify         | `release/verify_release_artifacts.sh`                                                                 | `RP_SKIP_VERIFY=1`      |
| 5   | publish-gitlab | `release/create_release_on_gitlab.sh`                                                                 | off; `--publish-gitlab` |
| 6   | publish-crates | `release/create_release_on_crates.io.sh --confirm`                                                    | off; `--publish-crates` |
| 7   | summary        | inline `SUMMARY.md`                                                                                   | always                  |

The two publish stages are outward-facing and cannot be undone, so they run only
when asked for. GitLab runs before crates.io: cargo-binstall resolves `bomscan`
from the GitLab release assets, which must exist when the crate goes live.

Preflight and parent-directory configuration: rustfmt and clippy search the
directories above the workspace for `rustfmt.toml` and `clippy.toml`. A checkout
below a directory that holds one (for example `~/repos/`) is linted with foreign
settings. Set `RP_RUSTFMT_CONFIG` to a rustfmt config file (passed as
`cargo fmt -- --config-path`) and `CLIPPY_CONF_DIR` to a directory with the
intended `clippy.toml` to pin them.

The sidecars are `<hex>  <basename>` files: `.sha-256`, `.sha-512`, `.sha3-512`
(Python hashlib), `.blake3-512` (`b3sum -l 64`, or the Python blake3 module) and
`.shake256-512` (64-byte SHAKE256, Python hashlib). A rebuilt version replaces
its lines in the cumulative SHA256SUMS; the lines of other versions are kept
byte for byte and in order.

Options:

- `-h`, `--help`, `-V`, `--version`, `-v`, `--verbose`, `-q`, `--quiet`,
  `-l FILE`, `--log FILE`, `--no-emoji`: the canonical ndaal options.
- `--dry-run`: print the resolved stage plan and exit; no lock, no log
  directory, nothing built or published.
- `--publish-gitlab`: run stage 5.
- `--publish-crates`: run stage 6.

Environment:

- `RP_SKIP_PREFLIGHT`, `RP_SKIP_BUILD`, `RP_SKIP_SIDECARS`, `RP_SKIP_VERIFY`:
  `1` skips the stage.
- `RP_BUILD_TARGETS`: space-separated subset of the six triples for stage 2.
- `RP_FAIL_FAST`: `1` (default) stops at the first failed stage; `0` runs the
  rest.
- `RP_LOG_ROOT`: log root (default `release/logs`).
- `RP_LOCK_FILE`: single-instance lock (default
  `release/.release_pipeline.lock`).
- `RP_RUSTFMT_CONFIG`, `CLIPPY_CONF_DIR`: see above.

Exit status:

- 0: every stage that ran passed.
- 1: a stage failed, or another run holds the lock.
- 2: a required tool is missing, or a `-l`/`--log` path guard failed.
- 64: usage error (unknown option, or an RP\_\* value that is not 0 or 1).

Example:

```bash
bash release/release_pipeline.sh --dry-run
bash release/release_pipeline.sh
bash release/release_pipeline.sh --publish-gitlab --publish-crates
```

## Index

- [`workspace_version`](#workspace_version)
- [`asset_name`](#asset_name)
- [`join_words`](#join_words)
- [`validate_switches`](#validate_switches)
- [`print_plan`](#print_plan)
- [`rp_on_exit`](#rp_on_exit)
- [`acquire_lock`](#acquire_lock)
- [`record_step`](#record_step)
- [`emit_summary`](#emit_summary)
- [`run_stage`](#run_stage)
- [`preflight`](#preflight)
- [`gen_five_sidecars`](#gen_five_sidecars)
- [`generate_sidecars`](#generate_sidecars)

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

### `validate_switches`

Check that the RP\_\* switches are 0 or 1 before any arithmetic sees them.

#### Exit codes

- **0**: All valid.
- **64**: Never returned: an invalid value exits the script with status 64.

### `print_plan`

Print the stage plan.

#### Arguments

- **$1** (string): The release version.

### `rp_on_exit`

EXIT handler: release the lock, then run the ndaal cleanup with the original
status.

### `acquire_lock`

Take the single-instance lock (a pid file created with noclobber), reclaiming it
from a dead holder.

#### Exit codes

- **0**: The lock is ours.
- **1**: Never returned: a live holder exits the script with status 1.

### `record_step`

Record a stage verdict.

#### Arguments

- **$1** (string): Stage name.
- **$2** (string): pass, fail or skip.
- **$3** (string): Detail (log path or reason).

### `emit_summary`

Write SUMMARY.md into the run's log directory and print it.

### `run_stage`

Run one stage with its output in its own log; stop the run on failure under
RP_FAIL_FAST=1.

#### Arguments

- **$1** (string): Stage name (also the log name).
- **...** (string): The command (a function name or a program and its
  arguments).

#### Exit codes

- **0**: Always, unless fail-fast stops the run.

### `preflight`

Stage 1: format, lint and test the workspace.

#### Exit codes

- **0**: All three passed.
- **1**: One failed.

### `gen_five_sidecars`

Write the five `<hex>  <basename>` sidecars of one file (run inside its
directory).

#### Arguments

- **$1** (string): The file's basename.

#### Exit codes

- **0**: All five written.
- **1**: A hash tool failed.

### `generate_sidecars`

Stage 3: sidecars, the per-version SHA256SUMS.txt and the cumulative SHA256SUMS.

#### Exit codes

- **0**: Written.
- **1**: No binary of the version is staged, or a hash tool failed.
