# Contributing

Thank you for helping with bomscan. This file says how to make a change that can
be merged into this fork. The command-line and HTTP interfaces are described in
[REFERENCE.md](REFERENCE.md), the repository layout in
[structure.md](structure.md).

## Before you start

- The repository has no code of conduct file yet. Be respectful in issues and
  pull requests.
- Report security issues as described in [SECURITY.md](SECURITY.md). Do not open
  a public issue for a vulnerability.
- For a large change, open an issue first. Then nobody does work that does not
  fit the direction of the project.

## Set up

You need Git and a stable Rust toolchain from <https://rustup.rs>. CI uses the
current stable toolchain.

1. Clone the repository and go into it:

   ```bash
   git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
   cd ndaal_public_bomscan
   ```

2. Activate the versioned Git hooks:

   ```bash
   git config core.hooksPath .githooks
   ```

3. Install `typos`. The pre-commit hook needs it:

   ```bash
   cargo install typos-cli --locked
   ```

4. Build the workspace:

   ```bash
   cargo build --workspace
   ```

5. Run the tests:

   ```bash
   cargo test --workspace --all-targets
   cargo test --workspace --doc
   ```

The known-answer tests scan small SBOMs against the live OSV.dev, NVD and CISA
KEV APIs. They need network access, so `cargo test` skips them. They check that
specific CVEs are or are not reported, not the total count, which changes as NVD
is updated. To run them:

```bash
cargo test -p bomscan --test known_answer_live -- --ignored --test-threads=1
```

## Make a change

1. Create a branch from `master`. In a fork of this repository, create it in
   your fork.
2. Keep one topic in one pull request.
3. Write the test first. A bug fix comes with a regression test.
4. Run the checks in "Rules every change meets" before you push.
5. Open a merge request on GitLab, or a pull request on the GitHub mirror,
   against `master`. Say what changes and why.

## Rules every change meets

- `cargo fmt --check` passes.
- `cargo clippy -- -D warnings` passes.
- `cargo test --workspace --all-targets` and `cargo test --workspace --doc`
  pass.
- The pre-commit hook in `.githooks/pre-commit` passes. It runs `typos`,
  `rustfmt`, `cargo check`, `clippy`, the tests and `cargo doc` on each commit.
- A change to a shell script passes `bash -n`, `shellcheck -o all` and its
  sibling `.bats` test, as the `Shell scripts` CI job runs them.
- A change to `bomscan-server` passes the Bruno API suite, see
  [test/bruno/run.README.md](test/bruno/run.README.md).
- A change to the HTML or CRA report passes the Playwright suite, see
  [test/playwright/run.README.md](test/playwright/run.README.md).
- A change that users or contributors notice has an entry under
  `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md).
- A change to a command, flag, exit code, environment variable or HTTP route
  updates [REFERENCE.md](REFERENCE.md).
- A change to the top-level layout updates [structure.md](structure.md).
- No secrets are in the change.

The CI workflow in `.github/workflows/ci.yml` runs the format, Clippy, test, ELF
hardening, shell, Bruno and Playwright jobs on every pull request. The scheduled
workflow in `.github/workflows/deep-testing.yml` runs fuzzing, Kani, Miri, long
proptest runs and cargo-mutants.

## Commit messages

Use the `type(scope): summary` form that the history already uses. The scope is
optional. The types in use are `chore`, `fix`, `test`, `build` and `docs`. Write
the summary in the imperative mood, in lowercase, without a full stop. For
example:

```text
test: skip the two large-input limit tests under Miri
```

A `Signed-off-by` line is not required.

## Merge requests and review

The maintainers are listed in [MAINTAINERS.md](MAINTAINERS.md). A maintainer
reviews each pull request and checks that:

- the CI jobs pass,
- the change has tests,
- `CHANGELOG.md` and `REFERENCE.md` are updated where the rules above require
  it.

The lead merges the pull request.

## Licence of contributions

Contributions are accepted under the [Apache License 2.0](LICENSE), the licence
of the project. Section 5 of that licence covers submitted contributions.

## Recognition

Your name is added to [AUTHORS.md](AUTHORS.md) after your first merged change,
if you agree. Your email address is listed only if you ask for it.

## Reporting bugs

Open an issue in the
[GitLab issue tracker](https://gitlab.com/vPierre/ndaal_public_bomscan/-/issues)
with:

- the bomscan version (`bomscan --version`),
- the operating system and architecture,
- the steps to reproduce,
- the expected and the actual behaviour,
- the SBOM file that caused the problem, if you can share it.
