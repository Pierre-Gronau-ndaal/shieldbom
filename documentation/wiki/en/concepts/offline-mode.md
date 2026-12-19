---
title: Offline mode
type: concept
paths:
  - crates/bomscan-core/src/vuln/mod.rs
  - crates/bomscan-core/src/db/mod.rs
  - crates/bomscan-cli/src/main.rs
  - crates/bomscan-cli/tests/offline_db_cli.rs
status: current
verified_commit: f5af823
created: 2026-12-19
updated: 2026-12-19
tags: [offline, air-gap, db]
---

## What it is

`bomscan scan --offline` checks components against the local SQLite snapshot
only, for hosts without network access.

## How this project uses it

- `commands::scan` calls `vuln::match_offline_with_path`, which calls
  `db::lookup_offline_with_path`
  ([local-database](../entities/local-database.md)). The database is
  `--db PATH`, or `~/.bomscan/vuln.db` without it; the age check reads the same
  file.
- No OSV, NVD or CISA KEV request is made, so `in_kev` is never set.
- The offline path records no scan gaps. A component the snapshot has no data
  for is not flagged. The exit code is therefore not 2 for an offline scan by
  itself; instead `AnalysisReport::offline` is true, the table does not print
  "No issues found." and the badge shows grey "offline scan" (see
  [scan-completeness](scan-completeness.md)).
- The CLI prints a note that only the local snapshot was consulted.
- Staleness (`db::staleness_days`): 30 days or older stops the scan with exit
  code 2 unless `--allow-stale`; 7 days or older gives a warning.
- The snapshot covers only the 16 seed packages that `db update` fetches; the
  [User Guide](../../../User_Guide.md) says an offline scan finds fewer
  vulnerabilities than an online scan.

### Air-gapped workflow

From the doc comment of `db::export`:

1. On a connected machine: `bomscan db update`.
2. `bomscan db export vuln-db.sqlite`.
3. Move the file to the air-gapped machine.
4. `bomscan db import vuln-db.sqlite` (validated, then replaced atomically).

A file with a newer schema version than the running bomscan is refused; an older
one (bomscan 0.3.8 and before) is read without migration.

### Tests

`crates/bomscan-cli/tests/offline_db_cli.rs` runs the real binary with a private
`$HOME`: schema version check, a 0.3.8 database and the PURL match.
`crates/bomscan-core/tests/db_home.rs` covers the `$HOME`-based library entry
points.

## Related

- [local-database](../entities/local-database.md)
- [cli](../entities/cli.md)
- [Administrator Guide](../../../Administrator_Guide.md)
