---
title: Versionsvergleich
type: entity
paths:
  - crates/bomscan-core/src/version.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [version, semver, cpe, kani]
---

Parst und ordnet die Versions-Strings aus SBOMs und Advisories und gleicht
CPE-Hersteller- und Produktnamen ab.

## Wo

`crates/bomscan-core/src/version.rs`.

## Was es tut

- `SemVer::parse(input) -> Option<SemVer>` akzeptiert `1.2.3`, Vorabversionen
  (`1.2.3-alpha.1`, `1.2.3-rc1`), Kurzformen (`1.2` ist `1.2.0`, `1` ist
  `1.0.0`), OpenSSL-Versionen mit Buchstaben
  (`1.0.1 < 1.0.1a < 1.0.1z < 1.0.1za < 1.0.2`) und ein viertes Segment
  (`1.2.3.4`, üblich in Firmware; `1.2.3` ist gleich `1.2.3.0`).
- Die Gleichheit folgt der Ordnung: `a == b` genau dann, wenn `a.cmp(b)` `Equal`
  ist.
- `VersionRange::from_nvd` baut einen Bereich aus den vier NVD-Grenzen. Eine
  vorhandene, aber nicht parsebare Grenze setzt `unparsed`, damit der Bereich
  nicht durch Weglassen der Grenze erweitert wird. Der Codekommentar hält den
  Grund fest: v0.3.2 meldete Heartbleed für OpenSSL 3.0.8.
- `fuzzy_vendor_match` vergleicht CPE-Hersteller- und Komponentennamen nach dem
  Entfernen von `NVD_NAME_SUFFIXES` (`_project`, `_software_foundation`,
  `_developers`, `_team`, `_org`). Ein leerer Name passt nie.
- `parse_cpe_parts` zerlegt einen CPE-String in `CpeParts`.

## Wichtige Aufrufer

- [nvd-client](nvd-client.md): CPE- und Bereichsprüfungen.
- [local-database](local-database.md): `range_contains` und
  `is_version_affected` in der Offline-Abfrage.

## Wie erweitern

- Die Kani-Beweise liegen im Modul `proofs` unter `#[cfg(kani)]` am Ende der
  Datei; ausführen mit `cargo kani -p bomscan-core`.
- Property-Tests: `crates/bomscan-core/tests/proptest_version.rs` (totale
  Ordnung, Parsen ohne Panik, Bereiche, die mit der Ordnung übereinstimmen,
  symmetrischer Herstellerabgleich).
- Miri führt die Unit-Tests von `version::` im Deep-Testing-Workflow aus.
- Eine neue Schreibweise von Versionen braucht einen Unit-Test, einen
  Proptest-Fall, wenn sie die Ordnung ändert, und eine Prüfung, dass die
  Kani-Harnesses weiterhin gelten.

## Verwandte Seiten

- [nvd-client](nvd-client.md)
- [testing-strategy](../concepts/testing-strategy.md)
