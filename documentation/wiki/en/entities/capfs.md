---
title: capfs (capability-based file writes)
type: entity
paths:
  - crates/bomscan-core/src/capfs.rs
  - crates/bomscan-core/tests/capfs_boundary.rs
  - crates/bomscan-core/tests/test_path_security.rs
  - crates/bomscan-cli/tests/capfs_cli.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [security, cap-std, filesystem]
---

Every file bomscan writes goes through a `cap_std::fs::Dir`, so a `..`
component, an absolute path or a symlink that leads outside the directory is
refused instead of followed.

## Where

`crates/bomscan-core/src/capfs.rs`.

## What it does

- `open_ambient_dir(path)` is the trust boundary and the only function that
  calls `cap_std::ambient_authority`. It is called with a directory the user
  named, the current directory (`init`) or `$HOME` (the database cache).
- `split_output_path(path)` splits a command-line output path into parent and
  file name without touching the file system. The name is one normal component;
  `.`, `..`, roots and empty paths are refused.
- `open_parent(path)` combines the two.
- `write_from(dir, name, src, mode)` and `write_bytes(...)` write and sync a
  file. `WriteMode::CreateNew` fails on an existing file in one system call;
  `WriteMode::Replace` truncates.
- `replace_atomically(dir, name, src)` writes a `cap_tempfile::TempFile`, syncs
  it and renames it over `name`.

### Users

| Caller                | Call                                     |
| --------------------- | ---------------------------------------- |
| `bomscan init`        | `CreateNew`, or `Replace` with `--force` |
| `scan --badge`        | `open_parent`, `Replace`                 |
| `db export`           | `open_parent`, `Replace`                 |
| `db import`           | `replace_atomically` in `~/.bomscan`     |
| `~/.bomscan` creation | `open_db_dir_in`                         |

Not covered: SQLite opens `vuln.db` by path, and the SBOM given on the command
line is read with ambient authority.

## How to extend

- New code that writes a file must take a `&Dir` and use these functions.
- `crates/bomscan-core/tests/capfs_boundary.rs` is a gate over every
  `crates/*/src/**/*.rs`: `std::fs` only on lines with an
  `// allow-std-fs: <reason>` comment, no ambient write helpers, and
  `ambient_authority` only in `capfs.rs`.
- Regression vectors: `crates/bomscan-core/tests/test_path_security.rs`,
  end-to-end cases in `crates/bomscan-cli/tests/capfs_cli.rs`, and the fuzz
  target `crates/bomscan-core/fuzz/fuzz_targets/fuzz_output_path.rs`.

## Related

- [local-database](local-database.md)
- [report](report.md)
- [cli](cli.md)
