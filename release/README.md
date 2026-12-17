# Release tooling for bomscan

This folder holds the release **tooling** of the bomscan workspace and, at
release time, the built per-target **binaries** of the CLI `bomscan` with their
checksum sidecars.

The workspace has three members. Two are published to crates.io; one is not:

| Member                  | Package          | Published              | Release binary |
| ----------------------- | ---------------- | ---------------------- | -------------- |
| `crates/bomscan-core`   | `bomscan-core`   | crates.io (first)      | none (library) |
| `crates/bomscan-cli`    | `bomscan`        | crates.io (then)       | `bomscan`      |
| `crates/bomscan-server` | `bomscan-server` | no (`publish = false`) | none           |

The version of every package is `[workspace.package] version` in the root
`Cargo.toml`. `[workspace.dependencies] bomscan-core` must name the same
version.

## What is tracked and what is uploaded

The binaries are large, so they are **not** committed (see `.gitignore` here).
They travel as **GitLab release assets** of
[vPierre/ndaal_public_bomscan](https://gitlab.com/vPierre/ndaal_public_bomscan),
where `cargo binstall bomscan` finds them.

Tracked in git: the scripts, their `*.bats` tests and `*.README.md` files, this
README, `.gitignore` and the cumulative `SHA256SUMS`. Ignored: `bomscan-*`
(binaries, sidecars, per-version manifests), `logs/` and the pipeline lock.

## Naming contract (cargo-binstall)

Every raw binary is named:

```text
bomscan-<version>-<triple>        # Linux and macOS
bomscan-<version>-<triple>.exe    # Windows
```

The name must match `[package.metadata.binstall]` in
`crates/bomscan-cli/Cargo.toml`
(`{repo}/-/releases/v{version}/downloads/{name}-{version}-{target}{binary-ext}`,
`pkg-fmt = "bin"`). The six triples:

| Platform                    | Triple                       |
| --------------------------- | ---------------------------- |
| Linux x86_64 (static, musl) | `x86_64-unknown-linux-musl`  |
| Linux ARM64 (static, musl)  | `aarch64-unknown-linux-musl` |
| macOS Intel                 | `x86_64-apple-darwin`        |
| macOS Apple Silicon         | `aarch64-apple-darwin`       |
| Windows x86_64              | `x86_64-pc-windows-gnu`      |
| Windows ARM64               | `aarch64-pc-windows-gnullvm` |

`verify_release_artifacts.sh` fails the release when an asset is missing,
wrongly named, not listed in `SHA256SUMS`, or does not match its checksums.
`bomscan --self-update` downloads the binary by this exact name and checks it
against `bomscan-<version>-SHA256SUMS.txt`, so a wrong name or checksum breaks
self-update as well as `cargo binstall`.

## Checksum sidecars (five families)

Every binary gets five sidecars in the `<hex>  <basename>` form, the same five
this repository keeps next to each CSAF advisory:

| Sidecar         | Algorithm                                  |
| --------------- | ------------------------------------------ |
| `.sha-256`      | SHA-256                                    |
| `.sha-512`      | SHA-512                                    |
| `.sha3-512`     | SHA3-512 (Python `hashlib`)                |
| `.blake3-512`   | BLAKE3 with 64-byte output (`b3sum -l 64`) |
| `.shake256-512` | SHAKE256 with 64-byte output (`hashlib`)   |

Plus a per-version `bomscan-<version>-SHA256SUMS.txt` (a release asset) and the
cumulative, tracked `SHA256SUMS`. A rebuilt version replaces its own lines in
`SHA256SUMS`; the lines of older versions stay as they are. Check with:

```sh
shasum -a 256 -c SHA256SUMS   # macOS
sha256sum -c SHA256SUMS       # Linux
```

## Pipeline stages

`release_pipeline.sh` is the orchestrator. Each stage logs to
`release/logs/<ISO-8601-UTC>/<stage>.log`, and the run ends with a `SUMMARY.md`
there.

| #   | Stage          | Runner                                                        | Switch                  |
| --- | -------------- | ------------------------------------------------------------- | ----------------------- |
| 1   | preflight      | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` | `RP_SKIP_PREFLIGHT=1`   |
| 2   | build          | `build_release_targets.sh` (`RP_BUILD_TARGETS` selects)       | `RP_SKIP_BUILD=1`       |
| 3   | sidecars       | inline: five sidecars and both SHA256SUMS files               | `RP_SKIP_SIDECARS=1`    |
| 4   | verify         | `verify_release_artifacts.sh`                                 | `RP_SKIP_VERIFY=1`      |
| 5   | publish-gitlab | `create_release_on_gitlab.sh`                                 | off; `--publish-gitlab` |
| 6   | publish-crates | `create_release_on_crates.io.sh --confirm`                    | off; `--publish-crates` |
| 7   | summary        | inline `SUMMARY.md`                                           | always                  |

Stages 5 and 6 are off by default: both are outward-facing, and a crates.io
upload cannot be undone. GitLab runs first, so the binstall assets exist when
the crate goes live.

rustfmt and clippy also read `rustfmt.toml` and `clippy.toml` from directories
above the workspace. If a parent directory holds one, pin the intended
configuration with `RP_RUSTFMT_CONFIG=<file>` (passed as
`cargo fmt -- --config-path`) and `CLIPPY_CONF_DIR=<dir>`.

## crates.io and the `.invalid` HEAD

This repository's automation sets `.git/HEAD` to the invalid ref
`refs/heads/.invalid`. `cargo build` is unaffected, but `cargo package` and
`cargo publish` abort ("Reference name cannot start with a dot") because libgit2
cannot resolve HEAD to stamp VCS information. `create_release_on_crates.io.sh`
therefore publishes from a **git-free staging copy** that keeps the workspace
layout: the root `Cargo.toml`, `Cargo.lock`, `README.md`, `LICENSE`, `NOTICE`,
`CHANGELOG.md` and `.cargo/config.toml`, plus the three crate directories
without `target/` and without the nested `fuzz/`, `hfuzz/` and `afl/`
workspaces. `bomscan-server` stays in the staged workspace so that `Cargo.lock`
remains valid under `--locked`.

- `--dry-run` runs one `cargo publish -p bomscan-core -p bomscan --dry-run`
  (cargo 1.90 or newer). cargo verifies `bomscan` against the locally packaged
  `bomscan-core`, so the dry-run works before `bomscan-core` is on crates.io.
- `--confirm` publishes `bomscan-core`, waits (bounded by `CRATES_POLL_TIMEOUT`,
  default 600 s) until the sparse index lists the new version, then publishes
  `bomscan`. Crates whose version is already on crates.io are skipped, so a
  re-run completes a partial publish.

## How to cut a release

```sh
# 0. bump [workspace.package] version and [workspace.dependencies]
#    bomscan-core in Cargo.toml, add the CHANGELOG.md section, commit on master

# 1. plan only (no build, no publish)
bash release/release_pipeline.sh --dry-run

# 2. preflight, build, sidecars, verify (no publish)
bash release/release_pipeline.sh

# 3. commit the updated release/SHA256SUMS on master (the GitLab step refuses
#    a dirty tree and checks the committed file), then check the plan
git add release/SHA256SUMS && git commit -m "release: bomscan <version> SHA256SUMS"
bash release/create_release_on_gitlab.sh --dry-run
bash release/create_release_on_crates.io.sh --dry-run

# 4. publish (outward-facing; crates.io cannot be undone)
RP_SKIP_PREFLIGHT=1 RP_SKIP_BUILD=1 \
  bash release/release_pipeline.sh --publish-gitlab --publish-crates
```

The GitLab step refuses unless the branch is `master` (`GITLAB_RELEASE_BRANCH`),
the work tree is clean, `release/SHA256SUMS` at HEAD lists every binary with its
current SHA-256, and the git remote `gitlab` (`GITLAB_REMOTE`; `origin` is the
GitHub mirror) exists. The project is `GLAB_REPO` (default
`vPierre/ndaal_public_bomscan`).

## Scripts

All scripts take the canonical ndaal options (`--help`, `--version`,
`--verbose`, `--quiet`, `--log FILE`, `--no-emoji`). Each has a `*.bats` test
and a generated `*.README.md` next to it.

| Script                           | Purpose                                                                 |
| -------------------------------- | ----------------------------------------------------------------------- |
| `release_pipeline.sh`            | Run the stages above; `--dry-run` prints the plan.                      |
| `build_release_targets.sh`       | Cross-compile `bomscan` with `cargo zigbuild` into `release/`.          |
| `verify_release_artifacts.sh`    | Check names, `SHA256SUMS` and the five sidecars of the six binaries.    |
| `create_release_on_gitlab.sh`    | Tag `v<version>`, push to `gitlab`, create the release, upload assets.  |
| `create_release_on_crates.io.sh` | Publish `bomscan-core`, then `bomscan`, from the git-free staging copy. |
