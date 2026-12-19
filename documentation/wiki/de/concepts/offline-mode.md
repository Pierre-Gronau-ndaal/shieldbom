---
title: Offline-Modus
type: concept
paths:
  - crates/bomscan-core/src/vuln/mod.rs
  - crates/bomscan-core/src/db/mod.rs
  - crates/bomscan-cli/src/main.rs
  - crates/bomscan-cli/tests/offline_db_cli.rs
status: current
verified_commit: f5af823
created: 2026-12-19
updated: 2026-12-19
tags: [offline, air-gap, db]
---

## Was es ist

`bomscan scan --offline` prüft Komponenten nur gegen den lokalen
SQLite-Schnappschuss, für Hosts ohne Netzwerkzugang.

## Wie dieses Projekt es nutzt

- `commands::scan` ruft `vuln::match_offline_with_path` auf, das
  `db::lookup_offline_with_path` aufruft
  ([local-database](../entities/local-database.md)). Die Datenbank ist
  `--db PATH`, ohne die Option `~/.bomscan/vuln.db`; die Altersprüfung liest
  dieselbe Datei.
- Es wird keine Anfrage an OSV, NVD oder CISA KEV gestellt, daher wird `in_kev`
  nie gesetzt.
- Der Offline-Pfad erfasst keine Scan-Lücken. Eine Komponente, für die der
  Schnappschuss keine Daten hat, wird nicht markiert. Der Exit-Code ist daher
  bei einem Offline-Scan für sich allein nicht 2; stattdessen ist
  `AnalysisReport::offline` wahr, die Tabelle gibt nicht "No issues found." aus
  und das Badge zeigt grau "offline scan" (siehe
  [scan-completeness](scan-completeness.md)).
- Die CLI gibt einen Hinweis aus, dass nur der lokale Schnappschuss abgefragt
  wurde.
- Alter (`db::staleness_days`): Ab 30 Tagen bricht der Scan mit Exit-Code 2 ab,
  außer mit `--allow-stale`; ab 7 Tagen gibt es eine Warnung.
- Der Schnappschuss deckt nur die 16 Seed-Pakete ab, die `db update` abruft; das
  [Benutzerhandbuch](../../../User_Guide.de.md) sagt, dass ein Offline-Scan
  weniger Schwachstellen findet als ein Online-Scan.

### Air-Gap-Ablauf

Aus dem Doc-Kommentar von `db::export`:

1. Auf einem Rechner mit Netzwerk: `bomscan db update`.
2. `bomscan db export vuln-db.sqlite`.
3. Die Datei auf den Rechner ohne Netzwerk bringen.
4. `bomscan db import vuln-db.sqlite` (geprüft, dann atomar ersetzt).

Eine Datei mit einer neueren Schemaversion als der des laufenden bomscan wird
abgelehnt; eine ältere (bomscan 0.3.8 und früher) wird ohne Migration gelesen.

### Tests

`crates/bomscan-cli/tests/offline_db_cli.rs` startet das echte Binärprogramm mit
einem privaten `$HOME`: Prüfung der Schemaversion, eine Datenbank von 0.3.8 und
der PURL-Abgleich. `crates/bomscan-core/tests/db_home.rs` deckt die
Bibliothekseinstiegspunkte ab, die auf `$HOME` beruhen.

## Verwandte Seiten

- [local-database](../entities/local-database.md)
- [cli](../entities/cli.md)
- [Administratorhandbuch](../../../Administrator_Guide.de.md)
