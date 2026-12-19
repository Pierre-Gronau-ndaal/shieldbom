---
title: SBOM-Parser und Lizenzprüfung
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

Liest eine SBOM-Datei und macht daraus die formatunabhängige Komponentenliste,
die jeder spätere Schritt nutzt.

## Wo

- `crates/bomscan-core/src/parser/mod.rs`: der Einstiegspunkt `parse_sbom`, die
  Formaterkennung, die Bereinigung der Namen und die gemeinsamen Fuzz-Rümpfe.
- `crates/bomscan-core/src/parser/spdx.rs`: SPDX 2.3 als JSON (`parse_json`) und
  Tag-Value (`parse_tag_value`).
- `crates/bomscan-core/src/parser/cyclonedx.rs`: CycloneDX als JSON
  (`parse_json`) und XML (`parse_xml`), Versionen 1.4 bis 1.7.
- `crates/bomscan-core/src/license/mod.rs`: die Lizenzprüfung, die über die
  geparsten Komponenten läuft.

## Was es tut

- `parse_sbom(path) -> Result<ParsedSbom>` öffnet die Datei einmal und nimmt die
  Größe vom geöffneten Handle, damit Größenprüfung und Lesen dieselbe Datei
  sehen. Dateien über 50 MB (`MAX_FILE_SIZE`) werden mit
  `BomscanError::InputTooLarge` abgelehnt; `read_capped` lehnt auch eine Datei
  ab, die nach der Prüfung gewachsen ist.
- `detect_format` prüft zuerst den Dateinamen (`.spdx.json`, `.spdx`,
  `.spdx.tv`, `.cdx.json`, `.bom.json`, `.cdx.xml`, `.bom.xml`), dann den Inhalt
  (`spdxVersion`, `bomFormat`, `SPDXVersion:` oder XML, das `cyclonedx`
  enthält). Bei CycloneDX wählt die Erkennung nur JSON oder XML; der Parser
  liest die Spezifikationsversion und setzt das `SourceFormat`, das die Berichte
  zeigen.
- Mehr als 100.000 Komponenten (`MAX_COMPONENT_COUNT`) sind ein Fehler
  (`BomscanError::TooManyComponents`).
- Der CycloneDX-XML-Parser lehnt jede Eingabe ab, die `<!DOCTYPE` oder
  `<!ENTITY` enthält (ohne Beachtung der Groß-/Kleinschreibung), als zusätzliche
  Verteidigungsschicht über `quick-xml`, das keine Entitäten expandiert.
- `sanitize_component_name` entfernt `../` und `..\` in einer Schleife, bis der
  Name stabil ist, und entfernt ein führendes `/` oder `\`.
- `fuzz_drive` (in der Dokumentation ausgeblendet) enthält einen Rumpf je
  Parser. Die vier Fuzz-Engines und die Proptest-Suite zur Totalität rufen alle
  diese Rümpfe auf; jeder Rumpf löst absichtlich eine Panik aus, wenn ein
  geparster Name noch eine Traversal-Sequenz enthält (`check_sanitized`).

### Lizenzprüfung

`license::check(components) -> Vec<LicenseIssue>` meldet drei Arten von
Problemen (`crates/bomscan-core/src/models.rs`): `CopyleftDetected`,
`UnknownLicense` und `MissingLicense`. Die Copyleft-Liste ist die Konstante
`COPYLEFT_LICENSES` (GPL, AGPL, LGPL, MPL-2.0, EUPL-1.2, CPAL-1.0, OSL-3.0 und
gängige Kurzformen). Jedes Lizenzproblem lässt den Scan mit Exit-Code 1 enden
(siehe [data-model](data-model.md)).

## Wichtige Aufrufer

- `commands::scan` und `commands::validate` in `crates/bomscan-cli/src/main.rs`.
- Die Fuzz-Ziele in `crates/bomscan-core/fuzz/`, `crates/bomscan-core/hfuzz/`
  und `crates/bomscan-core/afl/` sowie
  `crates/bomscan-core/tests/proptest_parser.rs`.
- Der Benchmark `crates/bomscan-core/benches/sbom.rs`.

## Wie erweitern

Zum Hinzufügen eines SBOM-Formats:

1. Eine Variante von `SourceFormat` und ihren `Display`-Text in
   `crates/bomscan-core/src/models.rs` ergänzen.
2. Das Format in `detect_format` erkennen und einen Match-Zweig in `parse_sbom`
   ergänzen.
3. Die Parser-Funktion schreiben; `sanitize_component_name` für jeden Namen
   aufrufen.
4. Einen `fuzz_drive`-Rumpf und einen test-fuzz-Wrapper `tf_*` ergänzen, dann
   ein Ziel in jedem Fuzz-Workspace (siehe
   [testing-strategy](../concepts/testing-strategy.md)).

## Verwandte Seiten

- [data-model](data-model.md)
- [vuln-router](vuln-router.md)
- [testing-strategy](../concepts/testing-strategy.md)
