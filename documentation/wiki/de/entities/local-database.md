---
title: Lokale Schwachstellendatenbank
type: entity
paths:
  - crates/bomscan-core/src/db/mod.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [db, sqlite, offline, schema]
---

Der SQLite-Schnappschuss in `~/.bomscan/vuln.db`, den `bomscan db` verwaltet und
den `scan --offline` liest.

## Wo

`crates/bomscan-core/src/db/mod.rs`. Öffentliche Einstiegspunkte:
`default_db_path`, `update`, `info`, `staleness_days`, `export`, `import`,
`lookup_offline`, `lookup_offline_with_path` und `SCHEMA_VERSION`.

## Was es tut

### Ort

`default_db_path` ist `$HOME/.bomscan/vuln.db`; die Funktion scheitert, wenn
`HOME` nicht gesetzt ist. Das Verzeichnis wird über [capfs](capfs.md) angelegt
(`open_db_dir`). SQLite öffnet die Datei danach über den Pfad, weil `rusqlite`
kein `cap_std::Dir` annehmen kann. Jede Verbindung wartet bis zu 30 Sekunden auf
eine Sperre (`BUSY_TIMEOUT`).

### Schemaversion 2

Die Version steht in `PRAGMA user_version`:

| Version | Bedeutung                                                            |
| ------- | -------------------------------------------------------------------- |
| 0       | Keine Version erfasst: bomscan 0.3.8 und älter oder eine neue Datei. |
| 1       | Nie geschrieben; reserviert für das unversionierte Layout.           |
| 2       | Fügt die Spalte `ranges` und die Tabelle `coverage` hinzu.           |

Eine Datenbank mit einer höheren Version wird abgelehnt
(`check_schema_version`). `init_schema` legt das Schema in einer Transaktion an
oder migriert es. Lesende Zugriffe (`open_db_read`) migrieren nicht: Eine ältere
Datenbank wird so gelesen, wie sie ist, und `lookup_offline_with_path` nutzt
einen leeren Wert für `ranges`, wenn die Spalte fehlt.

Tabellen: `vulnerabilities` (eindeutig über `id` und `purl`), `metadata`
(Schlüssel und Wert, zum Beispiel `last_updated`) und `coverage` (eine Zeile je
Seed-Paket: letzter Erfolg, letzter Versuch, letzter Fehler).

### `update`

- Fragt OSV.dev für jedes der 16 `SEED_PACKAGES` ab (Pakete für Cargo, PyPI,
  npm, Maven und Go), jeweils bis zur letzten Ergebnisseite, höchstens
  `MAX_PAGES` (10).
- Schreibt Advisories, Coverage-Zeilen und Metadaten in einer Transaktion
  (`store_update`).
- `last_updated` ändert sich nur, wenn jedes Paket vollständig abgerufen wurde;
  eine unvollständige Aktualisierung setzt die Altersprüfung daher nicht zurück.
- Liefert `UpdateReport`; `is_complete()` ist falsch, wenn ein Paket gescheitert
  ist. Die CLI endet dann mit Exit-Code 2.

### `info`, `staleness_days`

`info` gibt den Ort, die Anzahlen und eine Zusammenfassung der Abdeckung aus ("N
of M fetched completely in the last attempt" und die gescheiterten Pakete).
`staleness_days` liefert das Alter von `last_updated` in Tagen oder `None`.

### `export`, `import`

- `export(output)` kopiert die Datenbank über eine Capability für das
  Ausgabeverzeichnis (`capfs::open_parent`, `WriteMode::Replace`).
- `import(source)` prüft, dass die Datei eine SQLite-Datenbank mit einer
  lesbaren Schemaversion und den erwarteten Tabellen ist
  (`validate_bomscan_db`), und ersetzt dann `vuln.db` atomar
  (`capfs::replace_atomically`). Ein gleichzeitig laufender Scan sieht die alte
  oder die neue Datei, nie eine Teilkopie.

### Offline-Abfrage

- Eine Komponente mit PURL passt auf Zeilen, deren `purl` gleich der Paket-PURL
  (in Kleinbuchstaben) ist oder mit ihr beginnt, gefolgt von `@`, `?` oder `#`.
  Das ist kein Präfixabgleich mit `LIKE`, daher passt `pkg:cargo/serde` nicht
  auf `pkg:cargo/serde_json`.
- PyPI-Namen werden wie in PEP 503 normalisiert (`match_key`).
- Nur eine Komponente ohne PURL fällt auf den Paketnamen zurück.
- `is_version_affected` entscheidet je Zeile: Eine Version in der Liste ist
  betroffen; eine Version innerhalb eines Bereichs `SEMVER` oder `ECOSYSTEM` ist
  betroffen; "nicht betroffen" braucht eine Versionsliste oder
  `SEMVER`-Bereiche, die die Version alle ausschließen. `ECOSYSTEM`-Bereiche
  schließen eine Version nie aus. Alles andere wird gemeldet.
- `range_contains` geht die OSV-Ereignisse durch: `introduced` öffnet, `fixed`
  schließt (exklusiv), `last_affected` schließt (inklusiv).

## Wie erweitern

- Eine Schemaänderung braucht eine neue `SCHEMA_VERSION`, einen
  Migrationsschritt in `init_schema` und einen Lesepfad für ältere Dateien in
  `lookup_offline_with_path`.
- Funktionen, die `$HOME` lesen, werden in
  `crates/bomscan-core/tests/db_home.rs` getestet (ein Test je Binärprogramm,
  weil `HOME` für den ganzen Prozess gilt); die pfadbasierten Varianten
  (`info_at`, `staleness_days_at`, `open_db_dir_in`) tragen die Unit-Tests.

## Verwandte Seiten

- [offline-mode](../concepts/offline-mode.md)
- [osv-client](osv-client.md)
- [capfs](capfs.md)
- [Administratorhandbuch](../../../Administrator_Guide.de.md)
