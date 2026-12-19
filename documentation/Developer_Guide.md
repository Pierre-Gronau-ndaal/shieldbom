# bomscan developer guide

This guide is for people who change the bomscan source code. It describes the
workspace layout, the code conventions, the design principles and every test
layer in this repository, with the exact commands to run each one.

## Architecture overview

bomscan is a Rust workspace with three member crates. The root `Cargo.toml` sets
the shared version (0.3.9), the edition (2021), the license and all dependency
versions in `[workspace.dependencies]`. Member crates inherit them with
`workspace = true`.

| Crate            | Path                    | Kind    | Responsibility                                                                                                                                           |
| ---------------- | ----------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `bomscan-core`   | `crates/bomscan-core`   | library | SBOM parsers (SPDX JSON and tag-value, CycloneDX JSON and XML), vulnerability matching (OSV.dev, NVD, CISA KEV), license checks, reports, local database |
| `bomscan`        | `crates/bomscan-cli`    | binary  | The `bomscan` command line: `scan`, `validate`, `db`, `init` and `version`                                                                               |
| `bomscan-server` | `crates/bomscan-server` | binary  | The axum HTTP API that stores scan reports per account in SQLite; not published to crates.io                                                             |

### Crate boundaries

- `bomscan-core` holds all domain logic. Its modules are `parser`, `vuln`
  (`osv`, `nvd`, `kev`), `license`, `version`, `report` (table, JSON, SARIF,
  HTML, EU CRA report and badge), `db`, `models`, `errors` and `http`.
- `bomscan-core` has one optional feature, `cli` (on by default). It only
  derives `clap::ValueEnum` for the report output format. The fuzz crates use
  the library with `default-features = false`.
- `bomscan` (the CLI) parses arguments in `src/cli.rs`, writes project
  scaffolding in `src/init.rs` and calls into `bomscan-core` from `src/main.rs`.
  It contains no parser or matching logic.
- `bomscan-server` uses only the `models::AnalysisReport` type from
  `bomscan-core`. Routes are in `src/routes/` (`auth.rs`, `scans.rs`, `mod.rs`),
  storage is in `src/db.rs` and error mapping is in `src/errors.rs`.
- Every outbound HTTPS request goes through `bomscan-core/src/http.rs`.

The fuzz targets live in three separate Cargo workspaces under
`crates/bomscan-core/`: `fuzz/` (cargo-fuzz), `hfuzz/` (honggfuzz) and `afl/`
(AFL++). Each has its own `Cargo.lock`, so fuzzing dependencies never enter the
main workspace.

### Further architecture documentation

The full architecture description, with context, building-block, runtime and
deployment views, is in the [arc42 documentation](arc42/en/).

## Design principles

The following principles are visible in the code. Keep them when you change it.

- **Bounded input.** The parsers reject an SBOM file above 50 MiB before they
  read it, and an SBOM with more than 100 000 components. The server clamps the
  page size of scan lists.
- **Sanitized output.** Every parser passes component names through
  `sanitize_component_name`, which removes path traversal sequences. The fuzz
  bodies assert this invariant.
- **One fuzz body per parser.** `bomscan_core::parser::fuzz_drive` holds one
  function per parser. All four fuzz engines and the proptest suite call the
  same function.
- **Pinned trust.** The HTTP clients use rustls with the `ring` provider and
  trust only the Mozilla roots bundled into the binary. The operating system
  trust store is not used.
- **Capability-based writes.** Every file bomscan writes goes through a
  `cap_std::fs::Dir` from `bomscan_core::capfs`. Only `capfs::open_ambient_dir`
  uses ambient authority; everything below it takes a `&Dir`, so a `..` path or
  a symlink out of the directory is refused. Write new files through `capfs`,
  not through `std::fs`. SQLite still opens `vuln.db` by path. The test
  `crates/bomscan-core/tests/capfs_boundary.rs` fails on a new `std::fs` use
  without an `// allow-std-fs: <reason>` comment, on an ambient write, and on
  `ambient_authority` outside `capfs.rs` (skills/rust-path-security).
- **Hardened binaries.** The release profile uses fat LTO, one codegen unit,
  `panic = "abort"` and `overflow-checks = true`. Both binaries use mimalloc in
  secure mode as the global allocator. Linux targets get PIE, Full RELRO and a
  non-executable stack from `.cargo/config.toml`.
- **Evidence over configuration.** A hardening flag is not trusted until a check
  of the built binary confirms it (`scripts/verify_elf_hardening.sh`).
- **Offline by default.** `cargo test` does not reach the network. Tests that
  query live services are marked `#[ignore]` and run only on request.

## Code conventions

### Formatting and linting

The repository has no `rustfmt.toml` and no `clippy.toml`. The default rustfmt
style and the default Clippy lint set apply. CI rejects every Clippy warning.

Run these commands from the repository root before you commit:

```bash
cargo fmt --check
```

```bash
cargo clippy -- -D warnings
```

### Lint configuration

The root `Cargo.toml` has no `[workspace.lints]` table. The only lint setting is
in `crates/bomscan-core/Cargo.toml`: it declares `cfg(kani)` as an expected
configuration, so the Kani proof harnesses do not trigger the `unexpected_cfgs`
warning.

### Code style

`CONTRIBUTING.md` sets these rules:

- Follow standard Rust conventions; `cargo fmt` enforces the formatting.
- Keep functions focused and small.
- Prefer explicit error handling to `.unwrap()`.
- Add doc comments for public APIs.

### Pre-commit hook

The repository ships a Git pre-commit hook in `.githooks/pre-commit`. In the
first phase it repairs what it can: `cargo fmt --all`, `cargo clippy --fix`,
`cargo update --workspace` and, if installed, `lineguard --fix`. In the second
phase it stops the commit on the first failure of these checks: typos,
lineguard, lintscout, `cargo fmt --all --check`, `cargo check`, `cargo clippy`
with `-D warnings`, `cargo test --all-targets`, `cargo test --doc` and
`cargo doc --no-deps`. `.githooks/hooks.env` sets `RUST_LINTSCOUT_PATH=crates`.

To activate the hook in your clone:

1. Install the rustfmt and Clippy components.

   ```bash
   rustup component add rustfmt clippy
   ```

2. Point Git at the versioned hook directory.

   ```bash
   git config core.hooksPath .githooks
   ```

3. Optional: install `typos`, `lineguard` and `lintscout`. The hook skips
   `lineguard` and `lintscout` when they are not installed.

To skip the hook for one commit, set `SKIP_RUST_HOOKS=1`. The header of
`.githooks/pre-commit` lists all other settings.

### Dependency audit

`deny.toml` configures the `advisories` and `bans` checks of `cargo deny`. No CI
job runs them; run them before a release:

```bash
cargo deny check advisories bans
```

## Test layers

| Layer                     | Tool                      | Where                                         | Runs in CI                          |
| ------------------------- | ------------------------- | --------------------------------------------- | ----------------------------------- |
| Unit and integration      | `cargo test`              | all crates                                    | `ci.yml`, every push and PR         |
| Property-based            | proptest                  | `crates/bomscan-core/tests/`                  | `ci.yml`; long sweep nightly        |
| Live known-answer         | `cargo test -- --ignored` | `crates/bomscan-cli/tests/`                   | no                                  |
| Fuzzing (libFuzzer)       | cargo-fuzz                | `crates/bomscan-core/fuzz/`                   | `deep-testing.yml`, nightly         |
| Fuzzing (honggfuzz)       | cargo-hongg               | `crates/bomscan-core/hfuzz/`                  | `deep-testing.yml`, build only      |
| Fuzzing (AFL++)           | cargo-afl                 | `crates/bomscan-core/afl/`                    | `deep-testing.yml`, build only      |
| Fuzzing (test-fuzz)       | cargo-test-fuzz 8.1.1     | `parser::fuzz_drive::tf_*`                    | `deep-testing.yml`, 60 s per target |
| Model checking            | Kani 0.68.0               | `version.rs`, module `proofs`                 | `deep-testing.yml`, nightly         |
| Undefined behavior        | Miri                      | pure modules of `bomscan-core`                | `deep-testing.yml`, nightly         |
| Mutation testing          | cargo-mutants             | `bomscan-core`                                | `deep-testing.yml`, floor 90 %      |
| Benchmarks                | criterion                 | `crates/bomscan-core/benches/sbom.rs`         | no                                  |
| HTTP API contract         | Bruno                     | `test/bruno/`                                 | `ci.yml`                            |
| Report rendering and a11y | Playwright with axe-core  | `test/playwright/`                            | `ci.yml`                            |
| Shell scripts             | bash -n, ShellCheck, bats | `scripts/`, `test/bruno/`, `test/playwright/` | `ci.yml`                            |
| Binary hardening          | `verify_elf_hardening.sh` | `scripts/`                                    | `ci.yml` and `release.yml`          |

`deep-testing.yml` runs every night at 02:17 UTC and on manual dispatch.

[The test sequences](Test_Sequences.md) give the runnable commands, the pass
criterion and the current inventory of each layer.

## Run the unit, integration and property tests

1. Run all tests of all targets in the workspace.

   ```bash
   cargo test --workspace --all-targets
   ```

2. Run the documentation tests.

   ```bash
   cargo test --workspace --doc
   ```

The proptest suites run 512 or 1 024 cases in a normal run. To run the long
sweep that the nightly job runs, set `PROPTEST_CASES`:

```bash
PROPTEST_CASES=4096 cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
```

### Tests for code that uses the network or `$HOME`

The unit tests run offline. Three conventions keep the code that talks to
OSV.dev, NVD, CISA KEV or the local database testable without a network:

- Each client has a private function that takes the address as a parameter:
  `osv::query_batch_at`, `nvd::query_batch_at` (also the request headers and the
  delay between requests) and `kev::fetch_kev_lookup_at`. The public function
  only passes the real address. The tests call the `*_at` function.
- `vuln::test_http` (test builds only) has `serve`, which answers one canned
  HTTP response per connection on `127.0.0.1` and then stops listening,
  `response`, which builds such a response, and `block_on`. A test for paging, a
  retry or a failure gives `serve` the sequence of answers it needs. An address
  where nothing listens gives a connection error.
- The database functions that read `$HOME` (`default_db_path`, `import`,
  `export`, `info`, `staleness_days`, `lookup_offline`) are tested in
  `crates/bomscan-core/tests/db_home.rs`. `$HOME` is shared by the whole
  process, so that file holds a single test; do not add a second one there.

The report writers write to a `std::io::Write`. `report::write_report` takes the
output and the error stream, so a test renders a report into two buffers.
`render_with_product` passes stdout and stderr. The `colored` override is
global; a test that sets it takes the `COLOUR` lock in `report::tests`.

### Live known-answer tests

The known-answer tests in `crates/bomscan-cli/tests/known_answer_live.rs` scan
small SBOMs against the live OSV.dev, NVD and CISA KEV services. They check that
specific CVEs are or are not reported.

**NOTICE:** These tests send the component names and versions of the test SBOMs
to external services. Run them only on a host that is allowed to reach those
services.

```bash
cargo test -p bomscan --test known_answer_live -- --ignored --test-threads=1
```

## Run the fuzz engines

All four engines fuzz the same four parser targets: `cyclonedx_json`,
`cyclonedx_xml`, `spdx_json` and `spdx_tag_value`. The seed corpus is in
`crates/bomscan-core/fuzz/corpus/fuzz_<target>/`. The CI jobs for the fuzz
engines use the nightly toolchain.

### cargo-fuzz (libFuzzer)

1. Install cargo-fuzz.

   ```bash
   cargo install cargo-fuzz --locked
   ```

2. Go to the core crate.

   ```bash
   cd crates/bomscan-core
   ```

3. Fuzz one target for a fixed time. This example runs for 60 seconds.

   ```bash
   cargo +nightly fuzz run fuzz_cyclonedx_json -- -max_total_time=60
   ```

A crash is written to `crates/bomscan-core/fuzz/artifacts/`. The nightly job
fuzzes each target for 15 minutes.

### honggfuzz

1. Install the system libraries (Debian and Ubuntu package names).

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

4. Fuzz one target.

   ```bash
   cargo hongg run hfuzz_cyclonedx_json
   ```

### AFL++

1. Install cargo-afl.

   ```bash
   cargo install cargo-afl --version 0.18.2 --locked
   ```

2. Go to the AFL++ workspace.

   ```bash
   cd crates/bomscan-core/afl
   ```

3. Build AFL++ and the targets. `--force` rebuilds the AFL++ LLVM runtime when
   it was built for another Rust nightly; without it, `cargo afl config` stops
   with "AFL LLVM runtime was already built".

   ```bash
   cargo afl config --build --force && cargo afl build
   ```

4. Fuzz one target from the shared seed corpus.

   ```bash
   cargo afl fuzz -i ../fuzz/corpus/fuzz_spdx_json -o out target/debug/afl_spdx_json
   ```

### test-fuzz

The test-fuzz wrappers are `tf_cyclonedx_json`, `tf_cyclonedx_xml`,
`tf_spdx_json` and `tf_spdx_tag_value` in `parser::fuzz_drive`. The installed
`cargo-test-fuzz` must have the same version as the `test-fuzz` dev-dependency
(8.1.1).

1. Install cargo-test-fuzz.

   ```bash
   cargo install cargo-test-fuzz --version 8.1.1 --locked
   ```

2. Capture the corpus from the seed files.

   ```bash
   cargo test -p bomscan-core --lib parser::tests::test_fuzz_wrappers
   ```

3. Fuzz one wrapper for 60 seconds. cargo-test-fuzz 8 takes the target as its
   last argument, by its full path; it has no `--target` option.
   `cargo test-fuzz -p bomscan-core --list` shows the names. `--exit-code` turns
   off the AFL++ screen and exits with 0 when the time limit is reached.

   ```bash
   cargo test-fuzz -p bomscan-core --exact --exit-code --max-total-time 60 parser::fuzz_drive::tf_spdx_json
   ```

## Run the formal and dynamic checks

### Kani proofs

The proof harnesses are in the `proofs` module of
`crates/bomscan-core/src/version.rs`. They compile only under `cfg(kani)`.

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

### Miri

Miri runs the pure modules `version`, `license` and `parser`. SQLite and network
code cannot run under Miri. Tests that read very large inputs are marked
`#[cfg_attr(miri, ignore)]`.

1. Install the Miri component for the nightly toolchain.

   ```bash
   rustup +nightly component add miri
   ```

2. Run the tests under Miri.

   ```bash
   MIRIFLAGS=-Zmiri-disable-isolation PROPTEST_CASES=16 cargo +nightly miri test -p bomscan-core --lib -- version:: license:: parser:: --skip auto_generate --skip test_fuzz_wrappers
   ```

### cargo-mutants

The configuration is in `.cargo/mutants.toml`. It uses the `mutants` Cargo
profile from the root `Cargo.toml` and runs the tests with cargo-nextest. It
excludes tests, benchmarks, fuzz wrappers and the Kani proofs. The nightly job
fails when the mutation score of `bomscan-core` is below 90 %.

1. Install cargo-mutants and cargo-nextest.

   ```bash
   cargo install cargo-mutants cargo-nextest --locked
   ```

2. Run the mutants of the core crate.

   ```bash
   cargo mutants -p bomscan-core -j 4 --no-shuffle
   ```

The results are in `mutants.out/`. The file `mutants.out/outcomes.json` holds
the counts of caught, missed, timed-out and unviable mutants.

The nightly job computes the score as caught / (caught + missed + timeouts).
Unviable mutants do not count. A full run takes about an hour on the CI runner.
To check one file locally, give its path and let cargo-mutants run only the
library tests:

```bash
cargo mutants -p bomscan-core --file crates/bomscan-core/src/vuln/nvd.rs -j 2 -- --lib
```

`mutants.out/missed.txt` lists the mutants that no test detected. A test is
missing when a missed mutant changes what a user can observe. A few mutants
cannot change behavior, for example `|` to `^` on bits that never overlap; leave
those.

## Run the benchmarks

The criterion benchmarks in `crates/bomscan-core/benches/sbom.rs` measure the
hot paths of a scan with 10, 100, 1 000 and 10 000 components. Use them to
compare a change against a saved baseline on one quiet machine. Do not use them
as a merge gate.

1. Save a baseline before the change.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --save-baseline before
   ```

2. Make the change.

3. Compare against the baseline.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --baseline before
   ```

## Run the end-to-end suites

### Bruno API tests

The Bruno collection in `test/bruno/collections/` checks the HTTP contract of
`bomscan-server` in three folders: `auth`, `health` and `scans`. The runner
`test/bruno/run.sh` does not start the server. It needs `node` and `npm` and
runs the pinned Bruno CLI (`@usebruno/cli@3.2.2`) through `npm`. Read
[the runner reference](../test/bruno/run.README.md) for all options.

The server creates `bomscan-server.db` in its working directory and listens on
port 3000. Start it in a temporary directory, so the test database does not
pollute your clone.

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

Exit code 0 means that every folder passed and ran all of its requests. The
JUnit and JSON reports are in `test/bruno/results/` unless `BRUNO_RESULTS_DIR`
sets another directory.

### Playwright report tests

The Playwright suite checks the HTML report and the EU CRA report in Chromium,
Firefox and WebKit: rendering, script injection, no external requests and WCAG
2.2 AA with axe-core. The runner `test/playwright/run.sh` builds a fixture
vulnerability database from `test/fixtures/vuln-db.sql`, renders four reports
offline, serves them over HTTPS with a local development certificate and runs
the suite. It needs `node`, `sqlite3`, `openssl` and `curl`. Read
[the runner reference](../test/playwright/run.README.md) for all options.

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

Exit code 0 means that every test passed. To see the HTML report of the last
run, run `npm run report` in `test/playwright`.

## Run the shell and hardening checks

### Shell scripts and bats sister tests

Each Bash script has a sibling `.bats` test file and a sibling `.README.md`. The
bats files need bats 1.5.0 or later.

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

### ELF hardening check

`scripts/verify_elf_hardening.sh` reads Linux ELF executables with `readelf` and
checks four properties: PIE, RELRO, Full RELRO and a non-executable stack. It
needs GNU binutils and runs on Linux. Read
[the script reference](../scripts/verify_elf_hardening.README.md) for details.

1. Build the release binaries for the Linux target.

   ```bash
   cargo build --release --locked --target x86_64-unknown-linux-gnu -p bomscan -p bomscan-server
   ```

2. Check both binaries.

   ```bash
   bash scripts/verify_elf_hardening.sh target/x86_64-unknown-linux-gnu/release/bomscan target/x86_64-unknown-linux-gnu/release/bomscan-server
   ```

Exit code 0 means that every binary passed all four checks. Exit code 1 means
that at least one check failed. The release workflow runs the same check on each
Linux binary before it packages it.

## Security advisories

Security advisories are CSAF 2.1 documents in
`csaf/<year>/<number>/bomscan-sa-<year>-<number>.json`. Each advisory has five
checksum files next to it, with the suffixes `.sha-256`, `.sha-512`,
`.sha3-512`, `.shake256-512` and `.blake3-512`. This repository contains no
script that generates advisories or checksums. Report vulnerabilities as
described in [the security policy](../SECURITY.md).

## Contribution flow

[The contribution guide](../CONTRIBUTING.md) is the authoritative description.
In short:

1. Open an issue first for a change that is not trivial.
2. Fork the repository and create a feature branch from `master`.
3. Write tests for new behavior. For a bug fix, add a regression test.
4. Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`.
5. Open a pull request that explains what changed and why.

CI (`.github/workflows/ci.yml`) runs the format, Clippy, test, ELF hardening,
shell, Bruno and Playwright jobs on every pull request. A pull request must pass
all of them. [The changelog](../CHANGELOG.md) lists the changes per release.

## Related documents

- [Repository README](../README.md)
- [Contribution guide](../CONTRIBUTING.md)
- [Security policy](../SECURITY.md)
- [Changelog](../CHANGELOG.md)
- [Example SBOMs](../examples/README.md)
- [arc42 architecture documentation](arc42/en/)

## References

Specifications:

- [SPDX 2.3 specification](https://spdx.github.io/spdx-spec/v2.3/)
- [CycloneDX specification overview](https://cyclonedx.org/specification/overview/)
- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/)
- [OASIS CSAF 2.1 specification](https://docs.oasis-open.org/csaf/csaf/v2.1/)
- [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/)
- [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Tools and libraries:

- [The Cargo book](https://doc.rust-lang.org/cargo/)
- [rustfmt documentation](https://rust-lang.github.io/rustfmt/)
- [Clippy documentation](https://doc.rust-lang.org/clippy/)
- [Git documentation (`core.hooksPath`)](https://git-scm.com/doc)
- [typos spell checker](https://github.com/crate-ci/typos)
- [axum: the HTTP framework of the server](https://docs.rs/axum/latest/axum/)
- [rustls: the TLS library of the HTTP clients](https://docs.rs/rustls/latest/rustls/)
- [mimalloc: the allocator and its secure mode](https://github.com/microsoft/mimalloc)
- [proptest book](https://proptest-rs.github.io/proptest/)
- [Rust Fuzz Book: cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)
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
- [curl manual](https://curl.se/docs/manpage.html)

Related documents in this repository:

- [Test sequences](Test_Sequences.md)
- [bomscan reference: commands, options and HTTP API](../REFERENCE.md)
- [User guide](User_Guide.md)
- [Administrator guide](Administrator_Guide.md)
- [Contribution guide](../CONTRIBUTING.md)
- [arc42 architecture documentation](arc42/en/)
