---
title: SBOM parser and license check
type: entity
paths:
  - crates/bomscan-core/src/parser/mod.rs
  - crates/bomscan-core/src/parser/spdx.rs
  - crates/bomscan-core/src/parser/cyclonedx.rs
  - crates/bomscan-core/src/license/mod.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [parser, spdx, cyclonedx, license, fuzzing]
---

Reads one SBOM file and turns it into the format-independent component list that
every later step uses.

## Where

- `crates/bomscan-core/src/parser/mod.rs`: the entry point `parse_sbom`, the
  format detection, the name sanitizer and the shared fuzz bodies.
- `crates/bomscan-core/src/parser/spdx.rs`: SPDX 2.3 JSON (`parse_json`) and
  Tag-Value (`parse_tag_value`).
- `crates/bomscan-core/src/parser/cyclonedx.rs`: CycloneDX JSON (`parse_json`)
  and XML (`parse_xml`), versions 1.4 to 1.7.
- `crates/bomscan-core/src/license/mod.rs`: the license check that runs on the
  parsed components.

## What it does

- `parse_sbom(path) -> Result<ParsedSbom>` opens the file once and takes the
  size from the open handle, so the size check and the read see the same file.
  Files over 50 MB (`MAX_FILE_SIZE`) are refused with
  `BomscanError::InputTooLarge`; `read_capped` also refuses a file that grew
  after the check.
- `detect_format` looks at the file name first (`.spdx.json`, `.spdx`,
  `.spdx.tv`, `.cdx.json`, `.bom.json`, `.cdx.xml`, `.bom.xml`), then at the
  content (`spdxVersion`, `bomFormat`, `SPDXVersion:`, or XML that contains
  `cyclonedx`). For CycloneDX the detection only picks JSON or XML; the parser
  reads the spec version and sets the `SourceFormat` shown in reports.
- More than 100,000 components (`MAX_COMPONENT_COUNT`) is an error
  (`BomscanError::TooManyComponents`).
- The CycloneDX XML parser refuses any input that contains `<!DOCTYPE` or
  `<!ENTITY` (case-insensitive), as defence in depth on top of `quick-xml`,
  which does not expand entities.
- `sanitize_component_name` removes `../` and `..\` in a loop until the name is
  stable and strips a leading `/` or `\`.
- `fuzz_drive` (hidden from the docs) holds one body per parser. The four fuzz
  engines and the proptest totality suite all call these bodies; each body
  panics on purpose if a parsed name still contains a traversal sequence
  (`check_sanitized`).

### License check

`license::check(components) -> Vec<LicenseIssue>` reports three issue types
(`crates/bomscan-core/src/models.rs`): `CopyleftDetected`, `UnknownLicense` and
`MissingLicense`. The copyleft list is the constant `COPYLEFT_LICENSES` (GPL,
AGPL, LGPL, MPL-2.0, EUPL-1.2, CPAL-1.0, OSL-3.0 and common short forms). Any
license issue makes the scan exit with code 1 (see [data-model](data-model.md)).

## Key callers

- `commands::scan` and `commands::validate` in `crates/bomscan-cli/src/main.rs`.
- The fuzz targets in `crates/bomscan-core/fuzz/`, `crates/bomscan-core/hfuzz/`
  and `crates/bomscan-core/afl/`, and
  `crates/bomscan-core/tests/proptest_parser.rs`.
- The benchmark `crates/bomscan-core/benches/sbom.rs`.

## How to extend

To add an SBOM format:

1. Add a `SourceFormat` variant and its `Display` text in
   `crates/bomscan-core/src/models.rs`.
2. Detect it in `detect_format` and add a match arm in `parse_sbom`.
3. Write the parser function; call `sanitize_component_name` on every name.
4. Add a `fuzz_drive` body and a `tf_*` test-fuzz wrapper, then a target in each
   fuzz workspace (see [testing-strategy](../concepts/testing-strategy.md)).

## Related

- [data-model](data-model.md)
- [vuln-router](vuln-router.md)
- [testing-strategy](../concepts/testing-strategy.md)
