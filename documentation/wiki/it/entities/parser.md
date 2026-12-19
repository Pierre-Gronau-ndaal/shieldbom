---
title: Parser degli SBOM e verifica delle licenze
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

Legge un file SBOM e lo trasforma nell'elenco di componenti indipendente dal
formato che ogni passo successivo usa.

## Dove

- `crates/bomscan-core/src/parser/mod.rs`: il punto di ingresso `parse_sbom`, il
  rilevamento del formato, la pulizia dei nomi e i corpi di fuzzing comuni.
- `crates/bomscan-core/src/parser/spdx.rs`: SPDX 2.3 JSON (`parse_json`) e
  Tag-Value (`parse_tag_value`).
- `crates/bomscan-core/src/parser/cyclonedx.rs`: CycloneDX JSON (`parse_json`) e
  XML (`parse_xml`), versioni da 1.4 a 1.7.
- `crates/bomscan-core/src/license/mod.rs`: la verifica delle licenze eseguita
  sui componenti analizzati.

## Che cosa fa

- `parse_sbom(path) -> Result<ParsedSbom>` apre il file una sola volta e ricava
  la dimensione dall'handle aperto, così che il controllo della dimensione e la
  lettura vedano lo stesso file. I file oltre 50 MB (`MAX_FILE_SIZE`) vengono
  rifiutati con `BomscanError::InputTooLarge`; `read_capped` rifiuta anche un
  file cresciuto dopo il controllo.
- `detect_format` guarda prima il nome del file (`.spdx.json`, `.spdx`,
  `.spdx.tv`, `.cdx.json`, `.bom.json`, `.cdx.xml`, `.bom.xml`), poi il
  contenuto (`spdxVersion`, `bomFormat`, `SPDXVersion:`, oppure XML che contiene
  `cyclonedx`). Per CycloneDX il rilevamento sceglie solo fra JSON e XML; il
  parser legge la versione della specifica e imposta il `SourceFormat` mostrato
  nei rapporti.
- Più di 100.000 componenti (`MAX_COMPONENT_COUNT`) sono un errore
  (`BomscanError::TooManyComponents`).
- Il parser CycloneDX XML rifiuta qualunque input che contenga `<!DOCTYPE` o
  `<!ENTITY` (senza distinzione fra maiuscole e minuscole), come difesa in
  profondità oltre a `quick-xml`, che non espande le entità.
- `sanitize_component_name` rimuove `../` e `..\` in un ciclo finché il nome non
  è stabile e toglie un `/` o `\` iniziale.
- `fuzz_drive` (nascosto nella documentazione) contiene un corpo per ogni
  parser. I quattro motori di fuzzing e la suite proptest di totalità chiamano
  tutti questi corpi; ogni corpo va in panic di proposito se un nome analizzato
  contiene ancora una sequenza di attraversamento (`check_sanitized`).

### Verifica delle licenze

`license::check(components) -> Vec<LicenseIssue>` segnala tre tipi di problema
(`crates/bomscan-core/src/models.rs`): `CopyleftDetected`, `UnknownLicense` e
`MissingLicense`. L'elenco copyleft è la costante `COPYLEFT_LICENSES` (GPL,
AGPL, LGPL, MPL-2.0, EUPL-1.2, CPAL-1.0, OSL-3.0 e le forme abbreviate comuni).
Qualunque problema di licenza fa terminare l'analisi con il codice 1 (vedere
[data-model](data-model.md)).

## Chiamanti principali

- `commands::scan` e `commands::validate` in `crates/bomscan-cli/src/main.rs`.
- I target di fuzzing in `crates/bomscan-core/fuzz/`,
  `crates/bomscan-core/hfuzz/` e `crates/bomscan-core/afl/`, e
  `crates/bomscan-core/tests/proptest_parser.rs`.
- Il benchmark `crates/bomscan-core/benches/sbom.rs`.

## Come estenderlo

Per aggiungere un formato di SBOM:

1. Aggiungere una variante di `SourceFormat` e il suo testo `Display` in
   `crates/bomscan-core/src/models.rs`.
2. Rilevarlo in `detect_format` e aggiungere un ramo del match in `parse_sbom`.
3. Scrivere la funzione del parser; chiamare `sanitize_component_name` su ogni
   nome.
4. Aggiungere un corpo `fuzz_drive` e un wrapper test-fuzz `tf_*`, poi un target
   in ogni workspace di fuzzing (vedere
   [testing-strategy](../concepts/testing-strategy.md)).

## Correlati

- [data-model](data-model.md)
- [vuln-router](vuln-router.md)
- [testing-strategy](../concepts/testing-strategy.md)
