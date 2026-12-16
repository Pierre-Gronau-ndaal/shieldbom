# Architecture Communication Canvas

The elevator pitch of the ShieldBOM architecture, on one page. Template:
<https://canvas.arc42.org/architecture-communication-canvas> (CC BY-SA 4.0). The
full detail is in the arc42 sections under [`../en/`](../en/). Keep this file in
sync with the `.drawio`, `.svg` and `.png` siblings.

> System: ShieldBOM · Version: 0.3.5 · Date: 2026-12-16

## Requirements

### Value Proposition

- Find known vulnerabilities and license issues
- in SBOMs of embedded and IoT software.
- Never report a failed lookup as clean.
- CI-ready exit codes and SARIF output.

### Key Stakeholder

- Firmware and IoT developers
- CI pipeline operators
- Product security and CRA leads
- Server operators; upstream and fork maintainers

### Core Functions

- Parse SPDX 2.3 and CycloneDX 1.4-1.7
- Match via OSV.dev, NVD; enrich with CISA KEV
- License check; table/JSON/SARIF/HTML/CRA
- Offline DB, export/import; init; --sync upload

### Quality Requirements

- 1 Correctness: gaps force exit code 2
- 2 Security: limits, no XML DTDs, escaping
- 3 Portability: bundled TLS roots and SQLite
- 4 Offline operation for air-gapped hosts

## Solution

### Business Context

- In: SBOM file, CLI flags, environment
- Out: report on stdout, exit code 0/1/2
- HTTPS: OSV.dev query API, NVD CVE API 2.0,
- CISA KEV JSON feed
- Optional: shieldbom-server HTTP API

### Components/Modules

- shieldbom-core: parser, vuln, db, license,
- report, models, version, http
- shieldbom (CLI): cli.rs, main.rs, init.rs
- shieldbom-server: routes, db.rs, errors.rs

### Technologies

- Rust 2021, tokio, clap 4, reqwest 0.13
- rustls + ring, webpki-root-certs
- rusqlite 0.44 (bundled SQLite), axum 0.8
- serde, quick-xml, tera 2, mimalloc secure
- GitHub Actions, cross, fuzzers, Kani, Miri

## Risk

### Core Decisions

- Library plus two thin binaries
- SQLite for CLI cache and server
- axum for the API; SHA-256 hashed API keys
- Online by default, --offline as an option
- Route by PURL type; gaps instead of clean
- rustls/ring with bundled Mozilla roots
- mimalloc secure; PIE, RELRO, NX verified
- Reject XML DOCTYPE and ENTITY

### Risks and Missing Information

- Error exits use code 1, same as findings
- Server: plain HTTP, fixed 0.0.0.0:3000
- Open registration, no rate limit
- Default --server is an external host
- Narrow offline DB coverage
- --db flag unused; no key revocation API
- Slow NVD scans without an API key
