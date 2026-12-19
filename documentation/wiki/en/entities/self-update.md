---
title: Self-update
type: entity
paths:
  - crates/bomscan-cli/src/updater.rs
  - crates/bomscan-cli/tests/updater_transport.rs
  - crates/bomscan-cli/tests/updater_live.rs
  - crates/bomscan-cli/tests/update_cli.rs
  - crates/bomscan-cli/tests/self_update_is_mandatory.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [self-update, release, checksums]
---

`bomscan --check-update` and `bomscan --self-update`: find, download, verify and
install a newer release from the GitLab release host.

## Where

`crates/bomscan-cli/src/updater.rs`, called from `run_update` in
`crates/bomscan-cli/src/main.rs`.

## What it does

- Release host: `https://gitlab.com`, project `vPierre/ndaal_public_bomscan`
  (`DEFAULT_HOST`, `REPO_OWNER`, `REPO_NAME`).
- `check()` reports whether a newer stable release exists. `perform(disabled)`
  downloads the asset for the running target, checks its SHA-256 against
  `bomscan-<version>-SHA256SUMS.txt` of the same release and replaces the
  executable.
- The check is against a checksum manifest, not a signature. The module
  documentation states this limit: whoever can rewrite the binary at the source
  can also rewrite the manifest.
- Asset names: `bomscan-<version>-<triple>`, with `.exe` on Windows
  (`asset_name`). `KNOWN_TARGETS` lists the six release triples.
- Limits: download at most 64 MiB, checksum file at most 64 KiB, at most 5
  redirects and only to `https` (`redirect_allowed`), 30 seconds per request and
  300 seconds per download.
- The HTTP client is `bomscan_core::http::blocking_client_builder` (see
  [http-tls](http-tls.md)). `check` and `perform` run on their own OS thread
  (`on_own_thread`), because `reqwest::blocking` panics inside the tokio runtime
  of `main`.
- `--no-self-update` or a true value in `BOMSCAN_NO_SELF_UPDATE` (`1`, `true`,
  `yes`, `on`) refuses `--self-update`.

### Exit codes

| Code | Constant                  | Meaning                                   |
| ---- | ------------------------- | ----------------------------------------- |
| 0    | `EXIT_OK`                 | Up to date, updated, or host unreachable. |
| 1    | `EXIT_UPDATE_FAILED`      | `--self-update` failed; binary unchanged. |
| 3    | `EXIT_DISABLED_BY_POLICY` | `--self-update` refused by policy.        |
| 10   | `EXIT_UPDATE_AVAILABLE`   | `--check-update` found a newer release.   |

## How to extend

- Pure functions (`asset_name`, `sums_asset_name`, `is_newer`, `pick_latest`,
  `parse_sha256sums`, `env_flag_on`, `self_update_disabled`, `redirect_allowed`)
  carry unit tests and proptest invariants.
- `check_with` and `perform_with` take an `HttpClient`; the tests in
  `tests/updater_transport.rs` pass a canned transport, with no network.
- `tests/updater_live.rs` runs against the real host and is ignored by default.
- `tests/self_update_is_mandatory.rs` stops compiling if `self_update` becomes
  optional; the module must never move behind a cargo feature.

## Related

- [cli](cli.md)
- [http-tls](http-tls.md)
- [Administrator Guide](../../../Administrator_Guide.md)
