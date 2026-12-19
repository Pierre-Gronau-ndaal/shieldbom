---
title: NVD client
type: entity
paths:
  - crates/bomscan-core/src/vuln/nvd.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, nvd, cpe, rate-limit]
---

Queries the NVD CVE API 2.0 (`https://services.nvd.nist.gov/rest/json/cves/2.0`)
for components that OSV cannot answer, and for all components with `--nvd`.

## Where

`crates/bomscan-core/src/vuln/nvd.rs`.

## What it does

- `query_batch(components)` reads the API key from `BOMSCAN_NVD_API_KEY` and
  sends it as the `apiKey` header. A blank or invalid key gives a warning and
  the request goes without a key.
- Rate limit: 6500 ms between requests without a key, 650 ms with a key
  (`DELAY_WITHOUT_KEY`, `DELAY_WITH_KEY`).
- Timeouts: 10 seconds to connect, 60 seconds per request.
- The query uses `cpeName` when the component has a CPE, otherwise
  `keywordSearch` with the component name. Both go in as query parameters, so
  names such as `libstdc++` are percent-encoded.
- A component without a version is a gap and is not queried.
- Up to `MAX_PAGES` (5) result pages per component; more is a truncation gap. A
  200 response without `totalResults` is an error, not "0 results".
- Up to `MAX_ATTEMPTS` (3) per page for retryable errors: HTTP 429, HTTP 5xx and
  transport errors other than decode errors. HTTP 429 and 403 gap texts name
  `BOMSCAN_NVD_API_KEY`.
- CVEs with `vulnStatus` "Rejected" are dropped (`is_rejected`).
- `affects_component` checks the CPE configurations against the component
  version with [version](version.md) and returns `Confirmed`, `Unconfirmed` or
  `NotAffected`. `Unconfirmed` findings are kept with `unconfirmed = true`: no
  configuration data (common for "Awaiting Analysis"), or a version boundary
  that cannot be parsed.
- Gap texts leave out the request URL (`describe_error`), so SBOM strings are
  not echoed into reports.

## How to extend

- `query_batch_at(url, headers, delay, components)` is the test seam: tests pass
  a local server and a zero delay.
- Product matching (`cpe_matches_component`, `best_product_match`) uses
  `fuzzy_vendor_match` and `NVD_NAME_SUFFIXES` from
  `crates/bomscan-core/src/version.rs`.

## Related

- [vuln-router](vuln-router.md)
- [version](version.md)
- [scan-completeness](../concepts/scan-completeness.md)
