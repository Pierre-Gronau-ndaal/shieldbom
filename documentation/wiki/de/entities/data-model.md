---
title: Datenmodell und Fehler
type: entity
paths:
  - crates/bomscan-core/src/models.rs
  - crates/bomscan-core/src/errors.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [models, exit-codes, errors]
---

Die gemeinsamen Typen, die vom Parser über die Schwachstellenabfrage zu den
Berichten fließen, und die Regel für den Exit-Code.

## Wo

- `crates/bomscan-core/src/models.rs`: alle Datentypen.
- `crates/bomscan-core/src/errors.rs`: `BomscanError`.

## Was es tut

- `Component`: Name, Version, Lieferant, CPE, PURL, Lizenzen, Hashes und das
  `SourceFormat`, aus dem die Komponente stammt. `ParsedSbom` ist das erkannte
  Format plus die Komponentenliste.
- `VulnMatch`: ein Befund für eine Komponente. Neben CVE-ID, Schweregrad,
  CVSS-Wert und behobener Version trägt er `in_kev` und `kev_due_date` (CISA
  KEV) sowie `unconfirmed` (die NVD konnte nicht bestätigen, dass diese Version
  betroffen ist; siehe [nvd-client](nvd-client.md)).
- `Severity::from_cvss`: ab 9.0 Critical, ab 7.0 High, ab 4.0 Medium, über 0
  Low, sonst None. `Unknown` wird am höchsten einsortiert.
- `VulnSource`: `Nvd`, `Osv` oder `LocalDb`.
- `AnalysisReport`: das Ergebnis eines Scans. Neben den Befunden enthält er
  `scan_gaps`, `offline` und `unverified`, die drei Felder, die entscheiden, ob
  einem sauberen Ergebnis vertraut werden kann (siehe
  [scan-completeness](../concepts/scan-completeness.md)).
- `ScanGap`: eine Abfrage, die keine vertrauenswürdige Antwort lieferte
  (Komponente, Version, Quelle, Grund). `ScanGap::ALL_COMPONENTS` ist
  `(all components)`.

### Exit-Codes

`AnalysisReport::exit_code(threshold)`:

| Code | Bedeutung                                                                     |
| ---- | ----------------------------------------------------------------------------- |
| 2    | Mindestens eine Scan-Lücke. Hat Vorrang vor allem anderen.                    |
| 1    | Ein Befund auf oder über dem Schwellenwert oder ein beliebiges Lizenzproblem. |
| 0    | Keines von beidem.                                                            |

Die CLI endet auch bei einem Parse-Fehler, einem SBOM ohne Komponenten und einer
veralteten Offline-Datenbank mit Exit-Code 2 (siehe [cli](cli.md)).

### Fehler

`BomscanError` hat acht Varianten (`UnsupportedFormat`, `ParseError`,
`DatabaseError`, `NetworkError`, `FileNotFound`, `InputTooLarge`,
`TooManyComponents`, `MaliciousXml`). Ihr `Display`-Text ist Teil der Ausgabe
der CLI; der Unit-Test `display_text_is_stable` legt ihn fest.

## Wie erweitern

- Ein neues Feld an `AnalysisReport` oder `VulnMatch`, das älteres JSON nicht
  hat, braucht `#[serde(default)]`, wie `scan_gaps`, `offline`, `unverified` und
  `unconfirmed`.
- Eine Änderung der Exit-Code-Regel ändert den CI-Vertrag, den das
  [Benutzerhandbuch](../../../User_Guide.de.md) beschreibt; beides anpassen.

## Verwandte Seiten

- [scan-completeness](../concepts/scan-completeness.md)
- [report](report.md)
- [parser](parser.md)
