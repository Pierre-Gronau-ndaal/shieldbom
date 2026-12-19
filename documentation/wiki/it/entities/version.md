---
title: Confronto delle versioni
type: entity
paths:
  - crates/bomscan-core/src/version.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [version, semver, cpe, kani]
---

Analizza e ordina le stringhe di versione presenti negli SBOM e negli avvisi, e
confronta i nomi di fornitore e prodotto dei CPE.

## Dove

`crates/bomscan-core/src/version.rs`.

## Che cosa fa

- `SemVer::parse(input) -> Option<SemVer>` accetta `1.2.3`, le pre-release
  (`1.2.3-alpha.1`, `1.2.3-rc1`), le forme abbreviate (`1.2` è `1.2.0`, `1` è
  `1.0.0`), le release di OpenSSL con lettera
  (`1.0.1 < 1.0.1a < 1.0.1z < 1.0.1za < 1.0.2`) e un quarto segmento (`1.2.3.4`,
  frequente nel firmware; `1.2.3` è uguale a `1.2.3.0`).
- L'uguaglianza segue l'ordine: `a == b` esattamente quando `a.cmp(b)` è
  `Equal`.
- `VersionRange::from_nvd` costruisce un intervallo dai quattro limiti della
  NVD. Un limite presente ma non analizzabile imposta `unparsed`, così che
  l'intervallo non venga allargato scartandolo. Il commento nel codice ne
  registra il motivo: la v0.3.2 segnalava Heartbleed su OpenSSL 3.0.8.
- `fuzzy_vendor_match` confronta i nomi di fornitore CPE e di componente dopo
  aver rimosso `NVD_NAME_SUFFIXES` (`_project`, `_software_foundation`,
  `_developers`, `_team`, `_org`). Un nome vuoto non corrisponde mai.
- `parse_cpe_parts` divide una stringa CPE in `CpeParts`.

## Chiamanti principali

- [nvd-client](nvd-client.md): verifiche di CPE e intervalli.
- [local-database](local-database.md): `range_contains` e `is_version_affected`
  nella ricerca offline.

## Come estenderlo

- Le dimostrazioni Kani si trovano nel modulo `proofs` sotto `#[cfg(kani)]` alla
  fine del file; eseguirle con `cargo kani -p bomscan-core`.
- Test di proprietà: `crates/bomscan-core/tests/proptest_version.rs` (ordine
  totale, analisi che non va mai in panic, intervalli coerenti con l'ordine,
  corrispondenza simmetrica dei fornitori).
- Miri esegue i test unitari `version::` nel workflow Deep testing.
- Una nuova grafia di versione richiede un test unitario, un caso proptest se
  modifica l'ordine e una verifica che gli harness Kani siano ancora validi.

## Correlati

- [nvd-client](nvd-client.md)
- [testing-strategy](../concepts/testing-strategy.md)
