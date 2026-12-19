# bomscan test sequences

This document is the manually curated source of truth for the runnable test
sequences of the bomscan workspace. Each numbered section describes one test
layer. It gives the purpose, the prerequisites and the commands. It also gives
the pass criterion, the CI job and the current inventory. Section §13 lists what
the ndaal Definition of done asks for and this repository does not have yet.

Run every command from the repository root, unless a step tells you to go to
another directory. Update this document in the same change that adds, removes or
renames a test, a fuzz target, a proof or a suite.

## Overview

The layers form a pyramid. The fast layers at the bottom run on every pull
request. The slow and deep layers at the top run every night or by hand.

| §   | Layer                     | Tool                      | Inventory                      | Runs in CI                         |
| --- | ------------------------- | ------------------------- | ------------------------------ | ---------------------------------- |
| §1  | Unit and integration      | `cargo test`              | 604 tests                      | `ci.yml`, job `test`               |
| §2  | Property-based            | proptest                  | 26 properties in 3 files       | `ci.yml`; `deep-testing.yml` sweep |
| §3  | Live known-answer         | `cargo test -- --ignored` | 4 tests                        | no                                 |
| §4  | Benchmarks                | criterion                 | 3 groups in 1 file             | no                                 |
| §5  | Fuzzing                   | 4 engines                 | 4 targets per engine           | `deep-testing.yml`                 |
| §6  | Model checking            | Kani 0.68.0               | 4 proofs                       | `deep-testing.yml`, job `kani`     |
| §7  | Undefined behavior        | Miri                      | 3 pure modules                 | `deep-testing.yml`, job `miri`     |
| §8  | Mutation testing          | cargo-mutants             | `bomscan-core`, floor 90 %     | `deep-testing.yml`, job `mutants`  |
| §9  | HTTP API contract         | Bruno                     | 32 requests, 100 assertions    | `ci.yml`, job `bruno`              |
| §10 | Report rendering and a11y | Playwright with axe-core  | 30 tests in 3 browsers         | `ci.yml`, job `playwright`         |
| §11 | Shell scripts             | bash -n, ShellCheck, bats | 3 scripts, 183 bats tests      | `ci.yml`, job `shell`              |
| §12 | Binary hardening          | `verify_elf_hardening.sh` | 2 targets, 4 checks per binary | `ci.yml`, job `elf-hardening`      |

`ci.yml` runs on every push to `master` and on every pull request.
`deep-testing.yml` runs every night at 02:17 UTC and on manual dispatch.

## §1 Unit and integration tests

### Purpose

The unit tests check the functions of the three crates. They cover SBOM parsing,
version and range matching and the OSV.dev, NVD and CISA KEV clients. They also
cover the license checks, the report writers, the CLI and the HTTP server. They
run offline.

### Prerequisites

- The stable Rust toolchain.

### Sequence

1. Run all tests of all targets in the workspace.

   ```bash
   cargo test --workspace --all-targets
   ```

2. Run the documentation tests. The `--all-targets` pass does not include them,
   so this pass is mandatory.

   ```bash
   cargo test --workspace --doc
   ```

### Pass criterion

Both commands exit with code 0. Each `test result:` line shows `0 failed`. The
ignored count is 6: the 4 live tests of §3 and the 2 live self-update tests in
`crates/bomscan-cli/tests/updater_live.rs`.

### CI

`ci.yml`, job `test`, runs both commands on every pull request.

### Inventory

| Crate            | Location                                                                                                          | Tests |
| ---------------- | ----------------------------------------------------------------------------------------------------------------- | ----- |
| `bomscan-core`   | `src/` modules                                                                                                    | 445   |
| `bomscan-core`   | `tests/capfs_boundary.rs`, `tests/db_home.rs`, `tests/test_path_security.rs`                                      | 64    |
| `bomscan` (CLI)  | `src/` (library and binary)                                                                                       | 45    |
| `bomscan` (CLI)  | `tests/capfs_cli.rs`, `offline_db_cli.rs`, `self_update_is_mandatory.rs`, `update_cli.rs`, `updater_transport.rs` | 42    |
| `bomscan-server` | `src/`                                                                                                            | 8     |

The 445 tests in the modules of `bomscan-core` include 8 tests that the
`test_fuzz` attribute generates for the 4 test-fuzz wrappers of §5.4. The
OSV.dev, NVD and CISA KEV client tests answer from a local HTTP server
(`vuln::test_http`), so they also run offline. The 26 proptest properties of §2
and the ignored live tests of §3 are not in this table.

The workspace has no documentation tests yet. The `--doc` pass runs and reports
0 tests. Keep the pass, so that a new documentation example is tested.

## §2 Property-based tests

### Purpose

The proptest suites encode invariants, not single examples. They generate
inputs, check each invariant and shrink a failure to a minimal input. The parser
suite drives the same `parser::fuzz_drive` bodies as the four fuzz engines of
§5, so the fast `cargo test` gate also covers the fuzz contract.

### Prerequisites

- The stable Rust toolchain.

### Sequence

1. Run the three suites with their default case counts.

   ```bash
   cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
   ```

2. Optional: run the long sweep of the nightly job.

   ```bash
   PROPTEST_CASES=4096 cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
   ```

### Pass criterion

The command exits with code 0 and shows `0 failed` for each suite. When a
property fails, proptest writes the shrunk input to a `*.proptest-regressions`
file next to the suite. Commit that file with the fix. The next runs replay the
saved input first.

### CI

- `ci.yml`, job `test`, runs the suites with their default case counts.
- `deep-testing.yml`, job `proptest-long`, runs them with `PROPTEST_CASES=4096`.

### Inventory

All suites are in `crates/bomscan-core/tests/`.

| File                  | Properties | Default cases | Invariants                                                                                                                                                           |
| --------------------- | ---------- | ------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `proptest_version.rs` | 14         | 1 024         | version parsing never panics; display round-trips; order agrees with equality, is antisymmetric and transitive; range bounds; vendor matching; CPE 2.2 and 2.3 agree |
| `proptest_license.rs` | 4          | 1 024         | every issue is accounted for; a missing license is reported once; permissive and custom licenses raise nothing; copyleft is found inside SPDX expressions            |
| `proptest_parser.rs`  | 8          | 512           | the four parsers are total on arbitrary bytes; path-traversal component names never survive the four parsers                                                         |

`proptest_version.proptest-regressions` holds two saved failure cases.

## §3 Live known-answer tests

### Purpose

The known-answer tests scan small SBOMs against the live OSV.dev, NVD and CISA
KEV services. They check that specific CVEs are reported or are not reported.
They do not check total counts, because NVD changes every day. These tests find
gaps that offline unit tests cannot find, for example a version format that the
matcher does not compare.

**NOTICE:** These tests send the component names and versions of the test SBOMs
to OSV.dev, NVD and CISA KEV. A host policy can forbid this traffic. Run the
tests only on a host that is allowed to reach these services.

### Prerequisites

- The stable Rust toolchain.
- Network access to OSV.dev, NVD and CISA KEV.
- Optional: an NVD API key in `BOMSCAN_NVD_API_KEY`. Without a key, NVD permits
  few requests, and a scan can stop with a rate limit.

### Sequence

1. Optional: set your NVD API key.

   ```bash
   export BOMSCAN_NVD_API_KEY='<your-nvd-api-key>'
   ```

2. Run the ignored tests one at a time.

   ```bash
   cargo test -p bomscan --test known_answer_live -- --ignored --test-threads=1
   ```

### Pass criterion

The command exits with code 0 and shows `4 passed`. An incomplete scan (exit
code 2 of `bomscan`) fails the test. In most cases the cause is the NVD rate
limit: set `BOMSCAN_NVD_API_KEY` and run the tests again.

### CI

No workflow runs these tests. They are `#[ignore]` by default.

### Inventory

`crates/bomscan-cli/tests/known_answer_live.rs` has 4 tests. The fixtures are in
`crates/bomscan-cli/tests/fixtures/known-answer/`.

| Test                                   | Fixture                           |
| -------------------------------------- | --------------------------------- |
| `openssl_3_0_8_generic`                | `openssl-3.0.8-generic.cdx.json`  |
| `openssl_1_1_1k_conan`                 | `openssl-1.1.1k-conan.cdx.json`   |
| `openssl_1_0_1f_generic_heartbleed`    | `openssl-1.0.1f-generic.cdx.json` |
| `openssl_1_0_1g_generic_no_heartbleed` | `openssl-1.0.1g-generic.cdx.json` |

## §4 Benchmarks

### Purpose

The criterion benchmarks measure the hot paths of a scan. Use them to find out
if an optimization worked, on one quiet machine, against a saved baseline. Do
not use them as a merge gate: a shared CI runner is too noisy for wall-clock
comparisons.

### Prerequisites

- The stable Rust toolchain.
- One quiet machine. Do not run other heavy jobs during the measurement.

### Sequence

1. Save a baseline before the change.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --save-baseline before
   ```

2. Make the change.

3. Compare against the baseline.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --baseline before
   ```

### Pass criterion

There is no automatic pass criterion. Read the change that criterion reports for
each benchmark. A regression that is outside the noise threshold needs a reason
before you merge the change.

### CI

No workflow runs the benchmarks.

### Inventory

`crates/bomscan-core/benches/sbom.rs` builds its inputs from the example SBOMs
in `examples/`, with 10, 100, 1 000 and 10 000 components.

| Group           | Benchmarks                                           |
| --------------- | ---------------------------------------------------- |
| `parse_sbom`    | `cyclonedx_json` and `spdx_json`, one per input size |
| `version`       | `semver_parse`, `range_contains`                     |
| `license_check` | one per input size                                   |

## §5 Fuzzing

### Purpose

The four SBOM parsers read untrusted input. Four fuzz engines search for inputs
that make a parser panic, hang or accept unsafe output. Each engine calls the
same bodies in `parser::fuzz_drive`. Each body ignores bytes that are not UTF-8
and parses the text. It panics on purpose when a parsed SBOM breaks an
invariant, for example a path-traversal component name. Thus a fuzzer reports
unsafe output as a crash.

### Inventory

| Engine          | Location                     | Targets                                                                                  |
| --------------- | ---------------------------- | ---------------------------------------------------------------------------------------- |
| cargo-fuzz      | `crates/bomscan-core/fuzz/`  | `fuzz_cyclonedx_json`, `fuzz_cyclonedx_xml`, `fuzz_spdx_json`, `fuzz_spdx_tag_value`     |
| honggfuzz       | `crates/bomscan-core/hfuzz/` | `hfuzz_cyclonedx_json`, `hfuzz_cyclonedx_xml`, `hfuzz_spdx_json`, `hfuzz_spdx_tag_value` |
| AFL++           | `crates/bomscan-core/afl/`   | `afl_cyclonedx_json`, `afl_cyclonedx_xml`, `afl_spdx_json`, `afl_spdx_tag_value`         |
| test-fuzz 8.1.1 | `parser::fuzz_drive`         | `tf_cyclonedx_json`, `tf_cyclonedx_xml`, `tf_spdx_json`, `tf_spdx_tag_value`             |

The seed corpus is in `crates/bomscan-core/fuzz/corpus/fuzz_<target>/`. It has
10 files: 6 for `cyclonedx_json`, 2 for `spdx_json` and 1 each for
`cyclonedx_xml` and `spdx_tag_value`. The honggfuzz and AFL++ workspaces have
their own `Cargo.toml` and `Cargo.lock`.

### Prerequisites

- The nightly Rust toolchain.
- For honggfuzz: the system libraries `binutils-dev` and `libunwind-dev` (Debian
  and Ubuntu package names).

### Pass criterion

For every engine: the run stops at the time limit and reports no crash. A crash
input is a test case. Add it to the corpus or to a unit test, then fix the
parser.

### CI

| Engine     | Workflow and job                   | What the job does                                 |
| ---------- | ---------------------------------- | ------------------------------------------------- |
| cargo-fuzz | `deep-testing.yml`, job `fuzz`     | fuzzes each target for 15 minutes                 |
| honggfuzz  | `deep-testing.yml`, `fuzz-engines` | builds the targets                                |
| AFL++      | `deep-testing.yml`, `fuzz-engines` | builds the targets                                |
| test-fuzz  | `deep-testing.yml`, `fuzz-engines` | captures the corpus, fuzzes each wrapper for 60 s |

The `fuzz` job uploads the crash inputs as the artifact
`fuzz-artifacts-<target>` when it fails.

### §5.1 cargo-fuzz (libFuzzer)

1. Install cargo-fuzz.

   ```bash
   cargo install cargo-fuzz --locked
   ```

2. Go to the core crate.

   ```bash
   cd crates/bomscan-core
   ```

3. Make a work directory for the new corpus entries.

   ```bash
   mkdir -p /tmp/corpus
   ```

4. Fuzz one target for 15 minutes, as the nightly job does. Use the seed corpus
   as the second corpus directory.

   ```bash
   cargo +nightly fuzz run fuzz_cyclonedx_json /tmp/corpus fuzz/corpus/fuzz_cyclonedx_json -- -max_total_time=900
   ```

5. Do steps 3 and 4 again for `cyclonedx_xml`, `spdx_json` and `spdx_tag_value`.

cargo-fuzz writes a crash input to `crates/bomscan-core/fuzz/artifacts/`.

### §5.2 honggfuzz

1. Install the system libraries.

   ```bash
   sudo apt-get install -y binutils-dev libunwind-dev
   ```

2. Install cargo-hongg.

   ```bash
   cargo install cargo-hongg --locked
   ```

3. Go to the honggfuzz workspace.

   ```bash
   cd crates/bomscan-core/hfuzz
   ```

4. Build the targets. This is the step that the nightly job does.

   ```bash
   cargo build
   ```

5. Fuzz one target. Stop the run with Ctrl+C.

   ```bash
   cargo hongg run hfuzz_cyclonedx_json
   ```

### §5.3 AFL++

1. Install cargo-afl.

   ```bash
   cargo install cargo-afl --version 0.18.2 --locked
   ```

2. Go to the AFL++ workspace.

   ```bash
   cd crates/bomscan-core/afl
   ```

3. Build AFL++ and the targets. This is the step that the nightly job does.

   ```bash
   cargo afl config --build --force && cargo afl build
   ```

4. Fuzz one target from the shared seed corpus. Stop the run with Ctrl+C.

   ```bash
   cargo afl fuzz -i ../fuzz/corpus/fuzz_spdx_json -o out target/debug/afl_spdx_json
   ```

AFL++ writes crash inputs to `out/default/crashes/`.

### §5.4 test-fuzz

The installed `cargo-test-fuzz` must have the same version as the `test-fuzz`
dev-dependency (8.1.1).

1. Install cargo-test-fuzz.

   ```bash
   cargo install cargo-test-fuzz --version 8.1.1 --locked
   ```

2. Capture the corpus from the seed files. The unit test
   `parser::tests::test_fuzz_wrappers_take_the_seed_corpus` calls each wrapper
   with the seed corpus.

   ```bash
   cargo test -p bomscan-core --lib parser::tests::test_fuzz_wrappers
   ```

3. Fuzz each wrapper for 60 seconds, as the nightly job does.

   ```bash
   for t in tf_cyclonedx_json tf_cyclonedx_xml tf_spdx_json tf_spdx_tag_value; do cargo test-fuzz -p bomscan-core --exact --exit-code --max-total-time 60 "parser::fuzz_drive::$t"; done
   ```

## §6 Model checking with Kani

### Purpose

Kani proves properties of the version comparison for all inputs inside a bound,
not only for sampled inputs. A wrong version order or range check makes the
scanner report a CVE for a fixed version or miss a vulnerable one.

### Prerequisites

- Kani 0.68.0. Use this pinned version.
- The proofs compile only under `cfg(kani)`. `cargo test` does not run them.

### Sequence

1. Install Kani at the pinned version.

   ```bash
   cargo install --locked kani-verifier --version 0.68.0
   ```

2. Set up Kani.

   ```bash
   cargo kani setup
   ```

3. Go to the core crate.

   ```bash
   cd crates/bomscan-core
   ```

4. Run all proofs.

   ```bash
   cargo kani
   ```

### Pass criterion

The command exits with code 0. Kani reports `VERIFICATION:- SUCCESSFUL` for each
harness and ends with this summary line:

```text
Complete - 4 successfully verified harnesses, 0 failures, 4 total.
```

### CI

`deep-testing.yml`, job `kani`, runs the same sequence every night.

### Inventory

The 4 proof harnesses are in the `proofs` module of
`crates/bomscan-core/src/version.rs`.

| Proof                               | Property and bound                                                       |
| ----------------------------------- | ------------------------------------------------------------------------ |
| `order_agrees_with_eq`              | `Ord` agrees with `Eq` and is antisymmetric; four segments in 0..=255    |
| `half_open_range_agrees_with_order` | `[lo, hi)` contains `v` exactly when `lo <= v < hi`; segments in 0..=255 |
| `unparsed_range_matches_nothing`    | a range with an unparsed bound matches nothing; any range shape          |
| `numeric_part_is_total`             | `parse_numeric_part` never panics; every input of exactly 3 bytes        |

## §7 Undefined behavior with Miri

### Purpose

Miri runs the tests in an interpreter that detects undefined behavior, for
example an out-of-bounds access or an invalid pointer. It runs the pure modules
`version`, `license` and `parser` of `bomscan-core`. SQLite (C code) and network
code cannot run under Miri.

### Prerequisites

- The nightly Rust toolchain with the `miri` component.

### Sequence

1. Install the Miri component.

   ```bash
   rustup +nightly component add miri
   ```

2. Run the tests of the pure modules under Miri. The command skips the test-fuzz
   tests, because they start processes.

   ```bash
   MIRIFLAGS=-Zmiri-disable-isolation PROPTEST_CASES=16 cargo +nightly miri test -p bomscan-core --lib -- version:: license:: parser:: --skip auto_generate --skip test_fuzz_wrappers
   ```

### Pass criterion

The command exits with code 0. Miri reports no undefined behavior.

### CI

`deep-testing.yml`, job `miri`, runs the same command every night.

### Inventory

Two tests read very large inputs and are too slow in the interpreter. They have
the attribute `#[cfg_attr(miri, ignore)]`, so Miri skips them:

- `parser::tests::file_size_limit_is_inclusive`
- `parser::tests::component_limit_is_inclusive`

`cargo test` (§1) runs both tests.

## §8 Mutation testing with cargo-mutants

### Purpose

cargo-mutants changes the source code in small steps, for example it replaces
`==` with `!=`, and runs the tests for each change (a mutant). A mutant that no
test detects shows a test gap. Line coverage cannot show this gap.

### Prerequisites

- The stable Rust toolchain.
- cargo-mutants and cargo-nextest. `.cargo/mutants.toml` sets
  `test_tool = "nextest"`.
- The `mutants` Cargo profile in the root `Cargo.toml`. It inherits from `test`
  and turns off debug information.
- Some hours of machine time. The nightly job has a limit of 360 minutes.

### Sequence

1. Install cargo-mutants and cargo-nextest.

   ```bash
   cargo install cargo-mutants cargo-nextest --locked
   ```

2. Run the mutants of the core crate.

   ```bash
   cargo mutants -p bomscan-core -j 4 --no-shuffle
   ```

3. Calculate the mutation score from `mutants.out/outcomes.json`.

   ```bash
   jq '100 * .caught / (.caught + .missed + .timeout)' mutants.out/outcomes.json
   ```

4. Read `mutants.out/missed.txt`. For each missed mutant, write a test that
   fails on that mutant.

### Pass criterion

The mutation score `caught / (caught + missed + timeout)` is 90 % or more.
Unviable mutants (mutants that do not compile) are not part of the score.

### CI

`deep-testing.yml`, job `mutants`, runs step 2 every night, calculates the score
and fails below 90 %. The job uploads `mutants.out/` as the artifact
`mutants-out`.

### Inventory

`.cargo/mutants.toml` excludes these paths and functions from mutation:

- build scripts, tests, benchmarks and examples;
- the fuzz workspaces `fuzz/`, `hfuzz/` and `afl/`;
- `Debug` and `Display` implementations;
- the Kani proofs (`proofs::`), because only `cargo kani` runs them;
- the fuzz bodies (`fuzz_drive::`), because their only check is "no panic".

The nightly run of 2026-12-19 on commit `7fd92fb` measured 76 % on the whole of
`bomscan-core`: 787 mutants, 538 caught, 167 missed, 3 timeouts and 79 unviable.
That is below the floor, so the job failed. Most missed mutants were in the
OSV.dev, NVD and CISA KEV clients, the report writers and the `$HOME` based
database functions; the tests added after that run target them. An earlier
partial run measured 99 % on `version.rs`, `parser/mod.rs` and `license/mod.rs`
alone (109 mutants, 98 caught, 0 missed, 1 timeout, 10 unviable).

The run on commit `224ccfa`, with those tests, measured 96.9 %: 858 mutants, 742
caught, 18 missed, 6 timeouts and 92 unviable. 13 of the 18 missed mutants are
in functions that only pass the real OSV.dev, NVD or CISA KEV address, or the
real standard output, to a tested function (`query_batch`, `fetch_kev_lookup`,
`match_vulnerabilities`, `render`). 2 cannot change behavior. Tests for the
other 3 were added after that run.

## §9 HTTP API contract with Bruno

### Purpose

The Bruno collection checks the HTTP contract of `bomscan-server`: status codes,
error bodies, authentication, account isolation, paging, body limits and unknown
routes. Read [the runner reference](../test/bruno/run.README.md) for all options
of `test/bruno/run.sh`.

### Prerequisites

- The stable Rust toolchain.
- `node`, `npm` and `curl`. The runner runs the pinned Bruno CLI
  (`@usebruno/cli@3.2.2`) through `npm`.
- Port 3000 on `127.0.0.1` is free.

The runner does not start the server. The server creates `bomscan-server.db` in
its working directory. Start it in a temporary directory, so that the test
database does not pollute your clone.

### Sequence

1. Build the server.

   ```bash
   cargo build --locked -p bomscan-server
   ```

2. Store the repository path.

   ```bash
   repo="$(pwd)"
   ```

3. Go to a new temporary directory.

   ```bash
   cd "$(mktemp -d)"
   ```

4. Start the server in the background.

   ```bash
   "${repo}/target/debug/bomscan-server" &
   ```

5. Go back to the repository.

   ```bash
   cd "${repo}"
   ```

6. Make sure that the server answers. The expected output is `ok`.

   ```bash
   curl --silent --fail http://127.0.0.1:3000/health
   ```

7. Run the collection with the `development` environment.

   ```bash
   bash test/bruno/run.sh development
   ```

8. Stop the server.

   ```bash
   kill %1
   ```

### Pass criterion

`run.sh` exits with code 0. Each folder must pass, and the number of requests
that the Bruno CLI ran must equal the number of `.bru` files in the folder. A
truncated run fails. The JUnit and JSON reports are in `test/bruno/results/`,
unless `BRUNO_RESULTS_DIR` sets another directory.

### CI

`ci.yml`, job `bruno`, builds the server, starts it, waits for `/health`, runs
`bash test/bruno/run.sh --no-emoji development` and stops the server. The job
uploads the reports as the artifact `bruno-results`.

### Inventory

The collection is in `test/bruno/collections/`. The environment is
`test/bruno/environments/development.bru`.

| Folder   | Requests | Test assertions | Scope                                                               |
| -------- | -------- | --------------- | ------------------------------------------------------------------- |
| `auth`   | 8        | 27              | registration, duplicate and invalid input, wrong method, body limit |
| `health` | 3        | 9               | health check, wrong method, unknown route                           |
| `scans`  | 21       | 64              | credentials, create, retrieve, list, paging, isolation, body limit  |
| Total    | 32       | 100             |                                                                     |

## §10 Report rendering and accessibility with Playwright

### Purpose

bomscan has no web user interface. Its browser output is the HTML scan report
and the EU CRA report. The Playwright suite checks both reports in Chromium,
Firefox and WebKit: the content, script injection, no external requests and WCAG
2.2 AA with axe-core. Read
[the runner reference](../test/playwright/run.README.md) for all options of
`test/playwright/run.sh`.

### Prerequisites

- The stable Rust toolchain.
- `node`, `npm`, `sqlite3`, `openssl` and `curl`.
- Port 8443 is free. `PLAYWRIGHT_PORT` sets another port.

The runner builds a fixture vulnerability database from
`test/fixtures/vuln-db.sql` in a temporary `HOME`. It renders four reports
offline, serves them over HTTPS with a local development certificate, runs the
suite and stops the server.

### Sequence

1. Build the CLI.

   ```bash
   cargo build --locked -p bomscan
   ```

2. Go to the suite directory.

   ```bash
   cd test/playwright
   ```

3. Install the pinned npm packages.

   ```bash
   npm ci
   ```

4. Install the three browsers.

   ```bash
   npm run install:browser
   ```

5. Type-check the suite.

   ```bash
   npm run typecheck
   ```

6. Go back to the repository root.

   ```bash
   cd ../..
   ```

7. Render the reports and run the suite.

   ```bash
   bash test/playwright/run.sh
   ```

### Pass criterion

`run.sh` exits with code 0 and Playwright reports `30 passed`. To see the HTML
report of the last run, run `npm run report` in `test/playwright`.

### CI

`ci.yml`, job `playwright`, installs the browsers with their system
dependencies, type-checks the suite and runs
`bash test/playwright/run.sh --no-emoji`. The job uploads `playwright-report/`
and `test-results/` as the artifact `playwright-report`.

### Inventory

`test/playwright/tests/reports.spec.ts` has 10 tests. Each test runs in 3
browser projects (`chromium`, `firefox`, `webkit`), so a run has 30 tests. The
versions are pinned: `@playwright/test` 1.65.2 and `@axe-core/playwright`
4.14.1.

| Group                                 | Tests | Check                                                   |
| ------------------------------------- | ----- | ------------------------------------------------------- |
| HTML scan report                      | 1     | summary, components, vulnerabilities and license issues |
| EU CRA report                         | 1     | product identification and checklist                    |
| script injection                      | 4     | payloads in SBOM, database and metadata render as text  |
| self-contained reports                | 2     | a report loads nothing beyond itself                    |
| accessibility (WCAG 2.2 AA, axe-core) | 2     | no WCAG 2.2 AA violations                               |

## §11 Shell scripts and bats sister tests

### Purpose

Each Bash script in the repository has a sibling `.bats` test file and a sibling
`.README.md`. The checks find syntax errors, ShellCheck findings and changes to
the command-line contract of the scripts.

### Prerequisites

- Bash, ShellCheck and bats 1.5.0 or later.
- Optional: shfmt. Without it, the shfmt tests are skipped.

### Sequence

1. Check the syntax of the scripts.

   ```bash
   bash -n scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

2. Run ShellCheck with all optional checks.

   ```bash
   shellcheck -o all scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

3. Run the bats tests.

   ```bash
   bats scripts/verify_elf_hardening.bats test/bruno/run.bats test/playwright/run.bats
   ```

### Pass criterion

All three commands exit with code 0. bats prints `1..183` and no line that
starts with `not ok`. A test that cannot find an optional tool prints `# skip`
and does not fail.

### CI

`ci.yml`, job `shell`, runs the three commands.

### Inventory

| Script                            | bats file                           | Tests |
| --------------------------------- | ----------------------------------- | ----- |
| `scripts/verify_elf_hardening.sh` | `scripts/verify_elf_hardening.bats` | 63    |
| `test/bruno/run.sh`               | `test/bruno/run.bats`               | 59    |
| `test/playwright/run.sh`          | `test/playwright/run.bats`          | 61    |
| Total                             |                                     | 183   |

## §12 ELF hardening check

### Purpose

`scripts/verify_elf_hardening.sh` reads Linux ELF executables with `readelf` and
checks four properties: PIE, RELRO, Full RELRO and a non-executable stack (NX).
The build flags are configuration. The binary is the evidence. A missing file, a
symbolic link or a file that `readelf` cannot read is a failure. Read
[the script reference](../scripts/verify_elf_hardening.README.md) for details.

### Prerequisites

- Linux with GNU binutils (`readelf`).
- The stable Rust toolchain with the target `x86_64-unknown-linux-gnu`.

### Sequence

1. Build the release binaries for the Linux target.

   ```bash
   cargo build --release --locked --target x86_64-unknown-linux-gnu -p bomscan -p bomscan-server
   ```

2. Check both binaries.

   ```bash
   bash scripts/verify_elf_hardening.sh target/x86_64-unknown-linux-gnu/release/bomscan target/x86_64-unknown-linux-gnu/release/bomscan-server
   ```

### Pass criterion

Exit code 0: every binary passed all four checks. Exit code 1: at least one
check failed.

### CI

`ci.yml`, job `elf-hardening`, builds and checks the release binaries for two
targets: `bomscan` and `bomscan-server` for `x86_64-unknown-linux-gnu`, and
`bomscan` for `aarch64-unknown-linux-musl` (built with `cross`). The release
workflow runs the same check on each Linux binary before it packages it.

## §13 Gaps against the Definition of done

The ndaal Definition of done for Rust code asks for more test layers than this
repository has. This section records the gaps. It is not a procedure: none of
these sequences exist in the repository yet.

| Requirement of the Definition of done                                                                                        | State in this repository                                                                                                                                                                              |
| ---------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| sqlmap pass for every endpoint that takes dynamic input                                                                      | No sqlmap sequence. `GET /api/v1/scans` takes `limit` and `offset`, and the JSON bodies of `POST /api/v1/auth/register` and `POST /api/v1/scans` are dynamic input. The server stores data in SQLite. |
| Line coverage of 85 % or more (`cargo tarpaulin --fail-under 85`)                                                            | No coverage measurement and no coverage gate.                                                                                                                                                         |
| Mutation score of 90 % or more on every crate                                                                                | The nightly gate covers `bomscan-core` only. `bomscan` (CLI) and `bomscan-server` are not mutated.                                                                                                    |
| TLS test with testssl.sh                                                                                                     | No TLS test. `bomscan-server` serves plain HTTP on port 3000 and has no TLS listener.                                                                                                                 |
| Load test (goose or oha)                                                                                                     | No load test.                                                                                                                                                                                         |
| DAST scan (OWASP ZAP or another scanner)                                                                                     | No DAST scan.                                                                                                                                                                                         |
| Bruno baseline cases for conditional requests and HATEOAS `_links`                                                           | Not applicable yet: the API sends no `ETag` and no `_links`. The Bruno suite covers the other baseline cases.                                                                                         |
| Gate runner scripts in `tests/scripts/` (for example `test_proptest.sh`, `test_fuzzing_targets.sh`, `test_cargo_mutants.sh`) | Not present. The CI workflows call the tools directly.                                                                                                                                                |
| Fuzz runs with every engine (skills/rust-fuzzing)                                                                            | Only cargo-fuzz fuzzes in CI. The honggfuzz and AFL++ jobs build the targets but do not fuzz.                                                                                                         |

## References

Specifications and services:

- [SPDX 2.3 specification](https://spdx.github.io/spdx-spec/v2.3/)
- [CycloneDX specification overview](https://cyclonedx.org/specification/overview/)
- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [NVD API key request](https://nvd.nist.gov/developers/request-an-api-key)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: CPE 2.3 naming specification](https://csrc.nist.gov/pubs/ir/7695/final)
- [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Tools:

- [The Cargo book: `cargo test` and `cargo bench`](https://doc.rust-lang.org/cargo/)
- [The rustdoc book: documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
- [proptest book](https://proptest-rs.github.io/proptest/)
- [Rust Fuzz Book: cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)
- [libFuzzer options](https://llvm.org/docs/LibFuzzer.html)
- [honggfuzz](https://github.com/google/honggfuzz)
- [cargo-hongg (`hongg` crate)](https://docs.rs/hongg)
- [AFL++ documentation](https://aflplus.plus/docs/)
- [Rust Fuzz Book: afl.rs](https://rust-fuzz.github.io/book/afl.html)
- [test-fuzz](https://github.com/trailofbits/test-fuzz)
- [Kani Rust Verifier documentation](https://model-checking.github.io/kani/)
- [Miri](https://github.com/rust-lang/miri)
- [cargo-mutants documentation](https://mutants.rs/)
- [cargo-nextest](https://nexte.st/)
- [Criterion.rs user guide](https://bheisler.github.io/criterion.rs/book/)
- [Bruno CLI documentation](https://docs.usebruno.com/bru-cli/overview)
- [Playwright test documentation](https://playwright.dev/docs/intro)
- [axe-core for Playwright](https://playwright.dev/docs/accessibility-testing)
- [bats-core documentation](https://bats-core.readthedocs.io/)
- [ShellCheck](https://www.shellcheck.net/)
- [GNU binutils: `readelf`](https://sourceware.org/binutils/docs/binutils/readelf.html)
- [jq manual](https://jqlang.org/manual/)
- [SQLite: the `sqlite3` command](https://sqlite.org/cli.html)
- [curl manual](https://curl.se/docs/manpage.html)

Related documents in this repository:

- [Developer guide](Developer_Guide.md)
- [bomscan reference: commands, options and HTTP API](../REFERENCE.md)
- [Contribution guide](../CONTRIBUTING.md)
- [Bruno runner reference](../test/bruno/run.README.md)
- [Playwright runner reference](../test/playwright/run.README.md)
- [ELF hardening script reference](../scripts/verify_elf_hardening.README.md)
- [arc42 architecture documentation](arc42/en/)
