---
title: CLI entry point
type: entity
paths:
  - crates/bomscan-cli/src/main.rs
  - crates/bomscan-cli/src/cli.rs
  - crates/bomscan-cli/src/init.rs
  - crates/bomscan-cli/src/lib.rs
  - crates/bomscan-cli/Cargo.toml
status: current
verified_commit: f5af823
created: 2026-12-19
updated: 2026-12-19
tags: [cli, clap, scan, init]
---

The `bomscan` binary: argument parsing, the `scan`, `validate`, `db`, `init` and
`version` commands, and the exit codes.

## Where

- `crates/bomscan-cli/src/main.rs`: `main`, `run_update` and the `commands`
  module with one function per command.
- `crates/bomscan-cli/src/cli.rs`: the clap definitions (`Cli`, `Commands`,
  `ScanArgs`, `DbCommands`, `InitArgs`) and their tests.
- `crates/bomscan-cli/src/init.rs`: `bomscan init`.
- `crates/bomscan-cli/src/lib.rs`: the library target `bomscan_cli`, which
  exposes `cli` and `updater` so tests, proptest and fuzz targets can reach
  them.
- The package is named `bomscan`; `Cargo.toml` also holds the `cargo-binstall`
  metadata.

## What it does

- The global allocator is `mimalloc` in secure mode. Logging is
  `tracing-subscriber` with `RUST_LOG`-style filters (`EnvFilter`).
- `--check-update` and `--self-update` are handled first and end the process
  (see [self-update](self-update.md)). No subcommand prints the help and exits
  with code 2.

### `scan`

1. `--sync` without an API key is an error.
2. With `--offline`: the database is `--db PATH`, or `db::default_db_path()`
   without it. A database 30 days or older stops the scan with exit code 2
   unless `--allow-stale` is given; 7 days or older gives a warning
   (`db::staleness_days_of`). `--db` without `--offline` is a clap usage error
   (`requires = "offline"`).
3. `parser::parse_sbom`; a parse error or zero components exits with code 2.
4. Online: `vuln::match_vulnerabilities(components, --nvd)`. Offline:
   `vuln::match_offline_with_path` on the same database. Gaps are printed to
   stderr as "SCAN INCOMPLETE".
5. `license::check`, then `AnalysisReport::new(...)` with gaps, the offline flag
   and the unverified list.
6. `report::render_with_product` in the chosen `--format`. For `cra` a warning
   names missing product flags.
7. Optional `--badge <path>` and `--sync` (POST to `<server>/api/v1/scans` with
   a Bearer key; `--server` defaults to `https://api.shieldbom.com`, env
   `BOMSCAN_SERVER_URL`; key from `--api-key` or `BOMSCAN_API_KEY`).
8. Exit with `AnalysisReport::exit_code(--severity)`; the default threshold is
   `medium`.

### Other commands

- `validate <file>`: parse only; exit 0 or 2.
- `db update | info | export <output> | import <file>`: see
  [local-database](local-database.md). An incomplete `db update` exits with code
  2\.
- `init [--ci github|gitlab|none] [--force] [-y]`: writes `bomscan.toml` and,
  for `github`, `.github/workflows/bomscan.yml`, for `gitlab`,
  `gitlab-bomscan.yml`. Writes go through [capfs](capfs.md) in the current
  directory; an existing file is an error without `--force`.
- `version`: prints `bomscan <version>`.

## Caveats

- `--db` was parsed but never read until f5af823 (arc42 debt D1); the tests in
  `crates/bomscan-cli/tests/offline_db_cli.rs` now cover it.

## How to extend

- A new flag goes into `cli.rs`; the unit tests there check the clap definition
  (`Cli::command().debug_assert()`) and the help text.
- A new command needs a `Commands` variant, a match arm in `main` and a function
  in `commands`.
- Command-line end-to-end tests live in `crates/bomscan-cli/tests/`.
- Fuzz targets for the parser of the command line and the update helpers:
  `crates/bomscan-cli/fuzz/fuzz_targets/` (`fuzz_cli_parse`, `fuzz_sha256sums`,
  `fuzz_versions`).

## Related

- [self-update](self-update.md)
- [report](report.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [User Guide](../../../User_Guide.md)
- [REFERENCE.md](../../../../REFERENCE.md)
