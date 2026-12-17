# Repository structure

This document describes the layout of this repository. It lists the directories
and files that Git tracks at the top level, and the main directories below them.
It is checked by hand, see [Verification](#verification).

## Layout

```text
.
├── .cargo/                  # Cargo configuration
│   ├── config.toml          # ELF hardening flags per Linux target
│   └── mutants.toml         # cargo-mutants configuration
├── .githooks/               # Versioned Git hooks (core.hooksPath)
│   ├── hooks.env            # Settings for the pre-commit hook
│   └── pre-commit           # Format, lint, check, test and doc gate
├── .github/
│   └── workflows/
│       ├── ci.yml           # Format, Clippy, tests, ELF, shell, Bruno, Playwright
│       ├── deep-testing.yml # Fuzzing, Kani, Miri, proptest, cargo-mutants
│       └── release.yml      # Release archives on the GitHub mirror
├── assets/                  # Images used by README.md (demo.gif)
├── crates/                  # Rust workspace members
│   ├── bomscan-cli/         # Package and binary `bomscan` (CLI)
│   │   ├── src/             # lib.rs, cli.rs (arguments), updater.rs (self-update), init.rs, main.rs
│   │   ├── tests/           # CLI, capability writes, self-update and known-answer tests
│   │   └── fuzz/            # cargo-fuzz targets: SHA256SUMS, versions, CLI parse
│   ├── bomscan-core/        # Library: parsers, matching, licences, reports
│   │   ├── src/             # capfs (cap-std writes), db, license, parser, report, vuln
│   │   ├── tests/           # proptest, path-traversal suite, capfs boundary gate
│   │   ├── benches/         # criterion benchmarks
│   │   ├── fuzz/            # cargo-fuzz targets (parsers, output paths) and corpus
│   │   ├── afl/             # AFL++ targets
│   │   └── hfuzz/           # honggfuzz targets
│   └── bomscan-server/      # HTTP API server (axum, SQLite)
│       └── src/             # main.rs, db.rs, errors.rs, routes/
├── csaf/                    # CSAF security advisories
│   └── 2026/                # One directory per advisory, with checksums
├── examples/                # Example SPDX and CycloneDX SBOMs
├── release/                 # Release tooling (build, checksums, GitLab, crates.io)
│   └── SHA256SUMS           # Cumulative checksums of all released binaries
├── scripts/                 # Bash scripts with sibling README and bats test
├── test/
│   ├── bruno/               # Bruno API suite for bomscan-server
│   ├── fixtures/            # Test data (vulnerability database, SBOM)
│   └── playwright/          # Playwright and axe suite for HTML/CRA reports
├── .gitignore
├── .markdownlint.yaml       # markdownlint configuration
├── .mdformat.toml           # mdformat configuration
├── .rumdl.toml              # rumdl configuration
├── .shellcheckrc            # ShellCheck configuration
├── AUTHORS.md               # People who wrote the project
├── CHANGELOG.md             # Keep a Changelog history
├── CONTRIBUTING.md          # How to contribute
├── Cargo.lock
├── Cargo.toml               # Workspace manifest and shared dependencies
├── LICENSE                  # Apache License 2.0
├── MAINTAINERS.md           # Who decides and reviews
├── NOTICE                   # Attribution to ShieldBOM (upstream)
├── README.md
├── REFERENCE.md             # CLI and HTTP API reference
├── SECURITY.md              # How to report a vulnerability
├── deny.toml                # cargo-deny advisory policy for releases
├── structure.md             # This file
└── typos.toml               # typos spell-check configuration
```

## Conventions

- Rust code lives in `crates/`; each workspace member is one directory.
- Each Bash script has a sibling `.README.md` and a sibling `.bats` test next to
  it.
- Test suites that are not Cargo tests live under `test/`, one directory per
  tool.
- Each CSAF advisory has its own directory `csaf/<year>/<number>/`, with the
  JSON document and its checksum files.
- Community and reference documents live in the repository root.

## Rationale

- The library (`bomscan-core`) is a crate of its own, so the CLI, the server and
  other programs can use it. The server is not published (`publish = false`).
- The cargo-fuzz, AFL++ and honggfuzz harnesses are separate Cargo projects with
  their own `Cargo.lock`. They are not workspace members, so their tools are not
  needed for a normal build.

## Verification

No CI job checks this tree. Compare it with the tracked files before each
release and after a change to the top-level layout:

```bash
git ls-files | cut -d/ -f1 | sort -u
```
