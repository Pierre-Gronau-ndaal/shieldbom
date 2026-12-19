---
title: OSV.dev client
type: entity
paths:
  - crates/bomscan-core/src/vuln/osv.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, osv, purl]
---

Queries the OSV.dev API (`https://api.osv.dev/v1/query`) for each component that
the [vuln-router](vuln-router.md) sends to OSV.

## Where

`crates/bomscan-core/src/vuln/osv.rs`. The module is `pub(crate)` because the
local database and the router reuse some of its helpers.

## What it does

- `query_batch(components)` returns findings and scan gaps. It calls
  `query_batch_at(url, ...)`, which tests point at a local server.
- Timeouts: 10 seconds to connect, 30 seconds per request. The client comes from
  [http-tls](http-tls.md).
- `build_query` prepares the request:
  - drops the `distro` qualifier, because OSV reads it as a release name and
    answers "nothing" for spellings it does not know;
  - rewrites a Debian or Ubuntu binary package to its source package with the
    `upstream` qualifier (`to_source_package`); invalid names or versions in
    `upstream` leave the PURL unchanged;
  - sends a separate `version` only when the PURL has none, because OSV rejects
    a version in both places with HTTP 400.
- Each component is read to its last result page, up to `MAX_PAGES` (10). More
  pages is recorded as a gap ("results truncated").
- Findings read before a failure are kept, together with the gap.
- Gaps without a request: no PURL, no version, or OSV unreachable (see the
  unreachable streak in [vuln-router](vuln-router.md)).
- `cvss_v3_base_score` computes a CVSS v3 base score from a vector string, for
  advisories that publish only the vector.

## How to extend

- Change request shape in `build_query` and check the effect with the unit tests
  in the same file and with `crates/bomscan-cli/tests/known_answer_live.rs`
  (live, ignored by default).
- Keep the rule that a failure becomes a `ScanGap`; never return an empty list
  for a failed lookup.

## Related

- [vuln-router](vuln-router.md)
- [local-database](local-database.md) (uses the same API for `db update`)
- [scan-completeness](../concepts/scan-completeness.md)
