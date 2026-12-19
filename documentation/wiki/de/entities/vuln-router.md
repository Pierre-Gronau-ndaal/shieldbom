---
title: Schwachstellen-Router (OSV, NVD, KEV)
type: entity
paths:
  - crates/bomscan-core/src/vuln/mod.rs
  - crates/bomscan-core/src/vuln/kev.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, routing, dedup, kev]
---

Entscheidet, an welche Datenquelle jede Komponente geht, führt die Antworten
zusammen und ergänzt den Status aus CISA Known Exploited Vulnerabilities (KEV).

## Wo

- `crates/bomscan-core/src/vuln/mod.rs`: `match_vulnerabilities`,
  `match_offline`, Weiterleitung, Deduplizierung und der Test-HTTP-Server.
- `crates/bomscan-core/src/vuln/kev.rs`: der Client für den KEV-Katalog.
- Die Clients der Quellen: [osv-client](osv-client.md) (`vuln/osv.rs`) und
  [nvd-client](nvd-client.md) (`vuln/nvd.rs`).

## Was es tut

`match_vulnerabilities(components, use_nvd) -> Result<MatchOutcome>`, wobei
`MatchOutcome` `vulns`, `gaps` und `unverified` enthält.

### Weiterleitung (`route`)

- Eine PURL, deren Typ in `OSV_PURL_TYPES` steht, geht an OSV: `bitnami`,
  `cargo`, `composer`, `cran`, `gem`, `golang`, `hackage`, `hex`, `maven`,
  `npm`, `nuget`, `pub`, `pypi`, `swift`.
- Eine Distributions-PURL geht nur für die Paare (Typ, Namespace) in
  `OSV_DISTRO_NAMESPACES` an OSV: `deb/debian`, `deb/ubuntu`, `rpm/redhat`,
  `rpm/rocky-linux`, `rpm/suse`.
- Keine PURL oder ein anderer PURL-Typ (zum Beispiel `generic`, `github`,
  `conan`, `apk`) geht an die NVD.
- Eine Debian- oder Ubuntu-PURL ohne brauchbaren Qualifier `upstream` geht an
  OSV und an die NVD, weil OSV diese Distributionen nach Quellpaket indexiert.
- `use_nvd` (die CLI-Option `--nvd`) schickt zusätzlich jede Komponente an die
  NVD.

### Nicht erreichbare Hosts

Nach `UNREACHABLE_LIMIT` (3) aufeinanderfolgenden Fehlern beim Verbindungsaufbau
oder durch Timeout wird eine Quelle aufgegeben: Ihre restlichen Komponenten
werden ohne Anfrage zu Scan-Lücken. So kann ein Netzwerk, das Pakete verwirft,
keinen CI-Job blockieren.

### Deduplizierung (`deduplicate_vulns`)

Befunde werden über (Komponentenname, CVE-ID) zugeordnet. Beim Zusammenführen
gewinnt der CVSS-Wert der NVD, die behobene Version von OSV und die längere
Beschreibung; strukturierte Bereiche bleiben erhalten, und das Ergebnis ist nur
`unconfirmed`, wenn es beide Quellen waren. Die Ausgabe ist nach Komponentenname
und CVE-ID sortiert.

### Anreicherung mit KEV

`kev::fetch_kev_lookup` lädt den JSON-Feed von CISA KEV und setzt `in_kev` und
`kev_due_date` bei passenden Befunden. Ein nicht parsebares Fälligkeitsdatum
lässt die CVE in der Zuordnung (`build_lookup`). Kann der Katalog nicht geladen
werden und gibt es Befunde, wird eine Lücke für `(all components)` mit der
Quelle `CISA KEV` erfasst (`kev_gap`); ohne Befunde bleibt der Scan vollständig.

### Ungeprüfte Komponenten

`unverified_components` listet Debian- oder Ubuntu-Binärpakete, nach denen OSV
unter einem Namen gefragt wurde, den es womöglich nicht indexiert, und die weder
Befunde noch eine Lücke hatten. Sie ändern den Exit-Code nicht, verhindern aber
eine Aussage "sauber" (siehe
[scan-completeness](../concepts/scan-completeness.md)).

### Offline

`match_offline` ruft nur `db::lookup_offline` auf; siehe
[local-database](local-database.md) und
[offline-mode](../concepts/offline-mode.md).

## Wie erweitern

- Einen PURL-Typ erst nach einer Prüfung gegen die Live-API von OSV mit einem
  bekannt verwundbaren Paket in `OSV_PURL_TYPES` aufnehmen. Der Codekommentar
  erklärt die Kosten: Ein fälschlich gelisteter Typ erzeugt falsche saubere
  Ergebnisse; ein fehlender Typ kostet nur eine langsamere NVD-Abfrage.
- `test_http` (`#[cfg(test)]`) liefert vorbereitete HTTP-Antworten auf
  `127.0.0.1` für die Client-Tests von OSV, NVD und KEV; siehe
  [testing-strategy](../concepts/testing-strategy.md).

## Verwandte Seiten

- [osv-client](osv-client.md)
- [nvd-client](nvd-client.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [data-model](data-model.md)
