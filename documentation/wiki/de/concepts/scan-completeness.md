---
title: Vollständigkeit des Scans und Scan-Lücken
type: concept
paths:
  - crates/bomscan-core/src/models.rs
  - crates/bomscan-core/src/vuln/mod.rs
  - crates/bomscan-core/src/vuln/osv.rs
  - crates/bomscan-core/src/vuln/nvd.rs
  - crates/bomscan-core/src/report/mod.rs
  - crates/bomscan-core/src/report/badge.rs
  - crates/bomscan-core/src/report/sarif.rs
  - crates/bomscan-cli/src/main.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [completeness, scan-gap, exit-codes]
---

## Was es ist

Ein Schwachstellenscanner, der nach einer fehlgeschlagenen Abfrage "0
Schwachstellen" meldet, erzeugt falsche Sicherheit. bomscan behandelt jede
Abfrage, die keine vollständige, geparste Antwort lieferte, als erfasste Lücke
und stellt ein Ergebnis mit einer Lücke nie als sauber dar.

## Wie dieses Projekt es nutzt

Drei Signale am `AnalysisReport` (`crates/bomscan-core/src/models.rs`):

| Signal       | Gesetzt, wenn                                                                      | Wirkung auf den Exit-Code |
| ------------ | ---------------------------------------------------------------------------------- | ------------------------- |
| `scan_gaps`  | Eine Abfrage scheiterte, wurde abgeschnitten oder war nicht möglich.               | Exit-Code 2               |
| `unverified` | Ein Debian/Ubuntu-Binärpaket hatte keine Befunde und keinen Namen des Quellpakets. | Keine                     |
| `offline`    | Der Scan nutzte nur die lokale Datenbank.                                          | Keine                     |

Jedes der drei Signale verhindert eine Aussage "sauber": Die Tabelle gibt nicht
"No issues found." aus (`can_claim_no_issues` in `report/mod.rs`) und das Badge
ist nicht grün (`generate_badge_svg` in `report/badge.rs`).

Davon getrennt kann ein einzelner Befund `unconfirmed` sein: Die NVD konnte
nicht bestätigen, dass diese Version betroffen ist. Er bleibt im Bericht und
wird in `AnalysisStats::unconfirmed` gezählt.

### Woher Lücken kommen

- OSV ([osv-client](../entities/osv-client.md)): keine PURL, keine Version,
  HTTP-Fehler, unlesbare Antwort, mehr als 10 Ergebnisseiten, Host nicht
  erreichbar.
- NVD ([nvd-client](../entities/nvd-client.md)): keine Version, HTTP-Fehler nach
  Wiederholungen, mehr als 5 Ergebnisseiten, eine Antwort ohne `totalResults`,
  Host nicht erreichbar.
- Nach 3 aufeinanderfolgenden Fehlern wegen Nichterreichbarkeit wird eine Quelle
  aufgegeben, und ihre restlichen Komponenten werden ohne Anfrage zu Lücken
  ([vuln-router](../entities/vuln-router.md)).
- CISA KEV: eine Lücke `(all components)`, nur wenn der Katalog nicht abgerufen
  werden konnte und es Befunde gibt.

Befunde, die vor einem Fehler gelesen wurden, bleiben neben der Lücke erhalten,
damit eine Teilantwort keine bekannte CVE verbergen kann.

### Wie die Ausgaben es zeigen

- CLI: "Warning: SCAN INCOMPLETE" auf stderr mit bis zu 10 Lücken
  (`warn_scan_gaps` in `crates/bomscan-cli/src/main.rs`), Exit-Code 2.
- SARIF: eine `error`-Notification je Lücke, bis zu 50, dazu eine Anzahl; eine
  `warning` für ungeprüfte Komponenten.
- Badge: grau "scan incomplete", "offline scan" oder "0 vulns (unverified)".

`db update` folgt derselben Regel: Eine unvollständige Aktualisierung endet mit
Exit-Code 2 und lässt `last_updated` unverändert
([local-database](../entities/local-database.md)).

## Verwandte Seiten

- [data-model](../entities/data-model.md)
- [offline-mode](offline-mode.md)
- [report](../entities/report.md)
- [Fehlerbehebungshandbuch](../../../Troubleshooting_Guide.de.md)
