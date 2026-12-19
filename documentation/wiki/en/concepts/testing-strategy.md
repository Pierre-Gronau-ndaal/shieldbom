---
title: Testing strategy
type: concept
paths:
  - .github/workflows/ci.yml
  - .github/workflows/deep-testing.yml
  - .cargo/mutants.toml
  - crates/bomscan-core/src/vuln/mod.rs
  - crates/bomscan-core/src/parser/mod.rs
  - crates/bomscan-core/tests/
  - crates/bomscan-cli/tests/
  - crates/bomscan-core/fuzz/
  - crates/bomscan-core/hfuzz/
  - crates/bomscan-core/afl/
  - crates/bomscan-cli/fuzz/
  - test/bruno/
  - test/playwright/
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [testing, ci, fuzzing, kani, miri, mutants, proptest]
---

## What it is

Tests in tiers: fast checks on every push and pull request, slow checks nightly.
Network code is tested against local servers or canned transports; tests that
need the real services are ignored by default.

## How this project uses it

### Every push to `master` and every pull request (`.github/workflows/ci.yml`)

- `cargo fmt --check`, `cargo clippy -- -D warnings`.
- `cargo test --workspace --all-targets` and `cargo test --workspace --doc`.
- ELF hardening: release builds checked for PIE, Full RELRO and NX with
  `scripts/verify_elf_hardening.sh`.
- Shell scripts: `bash -n`, `shellcheck -o all` and `bats` for the scripts in
  `scripts/`, `test/` and `release/`.
- Bruno API tests against a running `bomscan-server` (`test/bruno/`).
- Playwright tests of the HTML and CRA reports (`test/playwright/`).

### Nightly at 02:17 UTC and on demand (`.github/workflows/deep-testing.yml`)

| Job             | What runs                                                                                                    |
| --------------- | ------------------------------------------------------------------------------------------------------------ |
| `fuzz`          | cargo-fuzz, 15 minutes each: `cyclonedx_json`, `cyclonedx_xml`, `spdx_json`, `spdx_tag_value`, `output_path` |
| `fuzz-cli`      | cargo-fuzz, 15 minutes each: `sha256sums`, `versions`, `cli_parse`                                           |
| `fuzz-engines`  | honggfuzz and AFL++ builds; test-fuzz 8.1.1, 60 seconds per wrapper                                          |
| `kani`          | `cargo kani` in `crates/bomscan-core` (Kani 0.68.0)                                                          |
| `miri`          | `cargo +nightly miri test` for `version::`, `license::`, `parser::`                                          |
| `proptest-long` | the three proptest suites with `PROPTEST_CASES=4096`                                                         |
| `mutants`       | `cargo mutants -p bomscan-core`; fails below a 90% score                                                     |

### Patterns in the code

- `*_at` functions: each network or `$HOME` entry point has a variant that takes
  the URL or path, for example `osv::query_batch_at`, `nvd::query_batch_at`,
  `kev::fetch_kev_lookup_at`, `db::info_at`, `db::staleness_days_at`,
  `db::open_db_dir_in`. Unit tests call these.
- `vuln::test_http` (`#[cfg(test)]` in `crates/bomscan-core/src/vuln/mod.rs`): a
  one-thread HTTP/1.1 server on `127.0.0.1` that serves canned responses in
  order. The OSV, NVD and KEV tests use it.
- `crates/bomscan-core/tests/db_home.rs` holds a single test, because it changes
  `HOME`, which is process-wide.
- `parser::fuzz_drive`: one body per parser, shared by cargo-fuzz, honggfuzz,
  AFL++, test-fuzz and `tests/proptest_parser.rs`.
- Live tests, ignored by default:
  `crates/bomscan-cli/tests/known_answer_live.rs` (known CVEs against OSV, NVD
  and KEV) and `crates/bomscan-cli/tests/updater_live.rs`.
- Gates as tests: `crates/bomscan-core/tests/capfs_boundary.rs` (see
  [capfs](../entities/capfs.md)) and
  `crates/bomscan-cli/tests/self_update_is_mandatory.rs`.

### Mutation testing

`.cargo/mutants.toml` uses the `mutants` profile from the workspace
`Cargo.toml`, `nextest`, a timeout multiplier of 3, and excludes tests, benches,
fuzz workspaces, `Display`/`Debug` code, Kani `proofs::` and `fuzz_drive::`
bodies, which `cargo test` cannot observe by design.

## Related

- [Test sequences](../../../Test_Sequences.md)
- [Developer Guide](../../../Developer_Guide.md)
- [CONTRIBUTING.md](../../../../CONTRIBUTING.md)
- [parser](../entities/parser.md)
- [version](../entities/version.md)
