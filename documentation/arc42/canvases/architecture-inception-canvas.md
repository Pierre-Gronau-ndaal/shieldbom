# Architecture Inception Canvas

The framing of ShieldBOM on one page. Template:
<https://canvas.arc42.org/architecture-inception-canvas> (CC BY-SA 4.0). The
content is reconstructed from the existing code, not from an inception workshop.
Keep this file in sync with the `.drawio`, `.svg` and `.png` siblings.

> System: ShieldBOM · Version: 0.3.5 · Date: 2026-12-16

## Goals

### Business Case

- Manufacturers of embedded and IoT products
- must know the vulnerable and copyleft
- components in their software (EU CRA).
- ShieldBOM checks the SBOM they already have.

### Functional Overview

- scan, validate, db update/info/export/import,
- init, version; --sync to a server
- Output: table, JSON, SARIF, HTML, CRA, badge

### Quality Goals

- 1 Correctness (no false clean result)
- 2 Security of untrusted input
- 3 Portability (self-contained binary)

## Context and constraints

### Business Context

- Users: developers, CI pipelines, API clients
- Data sources: OSV.dev, NVD API 2.0, CISA KEV
- Input: SPDX and CycloneDX SBOM files
- Optional backend: shieldbom-server

### Organisational Constraints

- Apache-2.0; fork of kazu11max17/shieldbom
- CI gates: fmt, clippy, tests, ELF hardening,
- Bruno, Playwright; nightly deep testing
- CSAF advisories for dependency updates

### Technical Constraints

- Rust 2021 Cargo workspace, three crates
- NVD rate limit: 6.5 s or 0.65 s with key
- Input limits: 50 MB, 100,000 components
- Targets: linux gnu/musl, macOS, Windows

## Solution and assessment

### Architectural Hypotheses

- One core library serves CLI and server
- PURL routing picks the best data source
- Gaps plus exit code 2 keep CI honest
- A copied SQLite file is enough offline
- Bundled TLS roots make a static binary portable

### Challenges and Risks

- Upstream data quality and availability
- Exit code 1 for both errors and findings
- Server security: plain HTTP, open signup
- Offline database coverage and freshness
- Long NVD scans without an API key
