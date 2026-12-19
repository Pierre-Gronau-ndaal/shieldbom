---
title: NVD-Client
type: entity
paths:
  - crates/bomscan-core/src/vuln/nvd.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, nvd, cpe, rate-limit]
---

Fragt die NVD CVE API 2.0 (`https://services.nvd.nist.gov/rest/json/cves/2.0`)
für Komponenten ab, die OSV nicht beantworten kann, und mit `--nvd` für alle
Komponenten.

## Wo

`crates/bomscan-core/src/vuln/nvd.rs`.

## Was es tut

- `query_batch(components)` liest den API-Schlüssel aus `BOMSCAN_NVD_API_KEY`
  und sendet ihn als Header `apiKey`. Ein leerer oder ungültiger Schlüssel führt
  zu einer Warnung, und die Anfrage geht ohne Schlüssel hinaus.
- Ratenbegrenzung: 6500 ms zwischen Anfragen ohne Schlüssel, 650 ms mit
  Schlüssel (`DELAY_WITHOUT_KEY`, `DELAY_WITH_KEY`).
- Timeouts: 10 Sekunden für den Verbindungsaufbau, 60 Sekunden je Anfrage.
- Die Abfrage nutzt `cpeName`, wenn die Komponente eine CPE hat, sonst
  `keywordSearch` mit dem Komponentennamen. Beide gehen als Query-Parameter
  hinein, daher werden Namen wie `libstdc++` prozentkodiert.
- Eine Komponente ohne Version ist eine Lücke und wird nicht abgefragt.
- Bis zu `MAX_PAGES` (5) Ergebnisseiten je Komponente; mehr ist eine Lücke wegen
  Abschneidens. Eine Antwort 200 ohne `totalResults` ist ein Fehler, nicht "0
  Ergebnisse".
- Bis zu `MAX_ATTEMPTS` (3) je Seite bei wiederholbaren Fehlern: HTTP 429, HTTP
  5xx und Transportfehler außer Dekodierfehlern. Die Lückentexte für HTTP 429
  und 403 nennen `BOMSCAN_NVD_API_KEY`.
- CVEs mit `vulnStatus` "Rejected" werden verworfen (`is_rejected`).
- `affects_component` prüft die CPE-Konfigurationen mit [version](version.md)
  gegen die Version der Komponente und liefert `Confirmed`, `Unconfirmed` oder
  `NotAffected`. Befunde `Unconfirmed` bleiben mit `unconfirmed = true`
  erhalten: keine Konfigurationsdaten (üblich bei "Awaiting Analysis") oder eine
  Versionsgrenze, die nicht parsebar ist.
- Die Lückentexte lassen die Anfrage-URL weg (`describe_error`), damit
  SBOM-Strings nicht in Berichten wiedergegeben werden.

## Wie erweitern

- `query_batch_at(url, headers, delay, components)` ist die Testnaht: Tests
  übergeben einen lokalen Server und eine Pause von null.
- Der Produktabgleich (`cpe_matches_component`, `best_product_match`) nutzt
  `fuzzy_vendor_match` und `NVD_NAME_SUFFIXES` aus
  `crates/bomscan-core/src/version.rs`.

## Verwandte Seiten

- [vuln-router](vuln-router.md)
- [version](version.md)
- [scan-completeness](../concepts/scan-completeness.md)
