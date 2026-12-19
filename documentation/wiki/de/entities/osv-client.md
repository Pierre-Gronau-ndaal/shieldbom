---
title: OSV.dev-Client
type: entity
paths:
  - crates/bomscan-core/src/vuln/osv.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, osv, purl]
---

Fragt die OSV.dev-API (`https://api.osv.dev/v1/query`) für jede Komponente ab,
die der [vuln-router](vuln-router.md) an OSV schickt.

## Wo

`crates/bomscan-core/src/vuln/osv.rs`. Das Modul ist `pub(crate)`, weil die
lokale Datenbank und der Router einige seiner Hilfsfunktionen wiederverwenden.

## Was es tut

- `query_batch(components)` liefert Befunde und Scan-Lücken. Es ruft
  `query_batch_at(url, ...)` auf, das die Tests auf einen lokalen Server
  richten.
- Timeouts: 10 Sekunden für den Verbindungsaufbau, 30 Sekunden je Anfrage. Der
  Client stammt aus [http-tls](http-tls.md).
- `build_query` bereitet die Anfrage vor:
  - entfernt den Qualifier `distro`, weil OSV ihn als Release-Namen liest und
    für Schreibweisen, die es nicht kennt, "nichts" antwortet;
  - schreibt ein Debian- oder Ubuntu-Binärpaket mit dem Qualifier `upstream` auf
    sein Quellpaket um (`to_source_package`); ungültige Namen oder Versionen in
    `upstream` lassen die PURL unverändert;
  - sendet eine separate `version` nur, wenn die PURL keine hat, weil OSV eine
    Version an beiden Stellen mit HTTP 400 ablehnt.
- Jede Komponente wird bis zu ihrer letzten Ergebnisseite gelesen, höchstens
  `MAX_PAGES` (10). Mehr Seiten werden als Lücke erfasst ("results truncated").
- Befunde, die vor einem Fehler gelesen wurden, bleiben zusammen mit der Lücke
  erhalten.
- Lücken ohne Anfrage: keine PURL, keine Version oder OSV nicht erreichbar
  (siehe die Serie von Nichterreichbarkeit in [vuln-router](vuln-router.md)).
- `cvss_v3_base_score` berechnet einen CVSS-v3-Basiswert aus einem
  Vektor-String, für Advisories, die nur den Vektor veröffentlichen.

## Wie erweitern

- Die Form der Anfrage in `build_query` ändern und die Wirkung mit den
  Unit-Tests in derselben Datei und mit
  `crates/bomscan-cli/tests/known_answer_live.rs` prüfen (live, standardmäßig
  ignoriert).
- Die Regel beibehalten, dass ein Fehler zu einer `ScanGap` wird; für eine
  gescheiterte Abfrage nie eine leere Liste zurückgeben.

## Verwandte Seiten

- [vuln-router](vuln-router.md)
- [local-database](local-database.md) (nutzt dieselbe API für `db update`)
- [scan-completeness](../concepts/scan-completeness.md)
