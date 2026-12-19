---
title: Local vulnerability database
type: entity
paths:
  - crates/bomscan-core/src/db/mod.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [db, sqlite, offline, schema]
---

The SQLite snapshot in `~/.bomscan/vuln.db` that `bomscan db` manages and that
`scan --offline` reads.

## Where

`crates/bomscan-core/src/db/mod.rs`. Public entry points: `default_db_path`,
`update`, `info`, `staleness_days`, `export`, `import`, `lookup_offline`,
`lookup_offline_with_path` and `SCHEMA_VERSION`.

## What it does

### Location

`default_db_path` is `$HOME/.bomscan/vuln.db`; it fails when `HOME` is not set.
The directory is created through [capfs](capfs.md) (`open_db_dir`). SQLite then
opens the file by path, because `rusqlite` cannot take a `cap_std::Dir`. Every
connection waits up to 30 seconds for a lock (`BUSY_TIMEOUT`).

### Schema version 2

The version is kept in `PRAGMA user_version`:

| Version | Meaning                                                      |
| ------- | ------------------------------------------------------------ |
| 0       | No version recorded: bomscan 0.3.8 and older, or a new file. |
| 1       | Never written; reserved for the unversioned layout.          |
| 2       | Adds the `ranges` column and the `coverage` table.           |

A database with a higher version is refused (`check_schema_version`).
`init_schema` creates or migrates the schema in one transaction. Readers
(`open_db_read`) do not migrate: an older database is read as it is, and
`lookup_offline_with_path` uses an empty `ranges` value when the column is
missing.

Tables: `vulnerabilities` (unique on `id` and `purl`), `metadata` (key and
value, for example `last_updated`) and `coverage` (one row per seed package:
last success, last attempt, last error).

### `update`

- Queries OSV.dev for each of the 16 `SEED_PACKAGES` (Cargo, PyPI, npm, Maven
  and Go packages), each to its last result page, up to `MAX_PAGES` (10).
- Writes advisories, coverage rows and metadata in one transaction
  (`store_update`).
- `last_updated` moves only when every package was fetched completely, so an
  incomplete update does not reset the staleness check.
- Returns `UpdateReport`; `is_complete()` is false when any package failed. The
  CLI then exits with code 2.

### `info`, `staleness_days`

`info` prints the location, counts and a coverage summary ("N of M fetched
completely in the last attempt" and the failed packages). `staleness_days`
returns the age of `last_updated` in days, or `None`.

### `export`, `import`

- `export(output)` copies the database through a capability for the output
  directory (`capfs::open_parent`, `WriteMode::Replace`).
- `import(source)` checks that the file is an SQLite database with a readable
  schema version and the expected tables (`validate_bomscan_db`), then replaces
  `vuln.db` atomically (`capfs::replace_atomically`). A scan running at the same
  time sees the old or the new file, never a partial copy.

### Offline lookup

- A component with a PURL matches rows whose `purl` equals the package PURL
  (lower case) or starts with it followed by `@`, `?` or `#`. This is not a
  `LIKE` prefix match, so `pkg:cargo/serde` does not match
  `pkg:cargo/serde_json`.
- PyPI names are normalised as PEP 503 does (`match_key`).
- Only a component without a PURL falls back to the package name.
- `is_version_affected` decides per row: a version in the list is affected; a
  version inside a `SEMVER` or `ECOSYSTEM` range is affected; "not affected"
  needs a version list or `SEMVER` ranges that all exclude the version.
  `ECOSYSTEM` ranges never rule a version out. Anything else is reported.
- `range_contains` walks the OSV events: `introduced` opens, `fixed` closes
  (exclusive), `last_affected` closes (inclusive).

## How to extend

- A schema change needs a new `SCHEMA_VERSION`, a migration step inside
  `init_schema`, and a read path for older files in `lookup_offline_with_path`.
- Functions that read `$HOME` are tested in
  `crates/bomscan-core/tests/db_home.rs` (one test per binary, because `HOME` is
  process-wide); path-based variants (`info_at`, `staleness_days_at`,
  `open_db_dir_in`) carry the unit tests.

## Related

- [offline-mode](../concepts/offline-mode.md)
- [osv-client](osv-client.md)
- [capfs](capfs.md)
- [Administrator Guide](../../../Administrator_Guide.md)
