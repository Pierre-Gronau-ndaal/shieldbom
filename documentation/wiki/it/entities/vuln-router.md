---
title: Router delle vulnerabilità (OSV, NVD, KEV)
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

Decide a quale fonte di dati inviare ogni componente, unisce le risposte e
aggiunge lo stato CISA Known Exploited Vulnerabilities (KEV).

## Dove

- `crates/bomscan-core/src/vuln/mod.rs`: `match_vulnerabilities`,
  `match_offline`, l'instradamento, la deduplicazione e il server HTTP di test.
- `crates/bomscan-core/src/vuln/kev.rs`: il client del catalogo KEV.
- I client delle fonti: [osv-client](osv-client.md) (`vuln/osv.rs`) e
  [nvd-client](nvd-client.md) (`vuln/nvd.rs`).

## Che cosa fa

`match_vulnerabilities(components, use_nvd) -> Result<MatchOutcome>`, dove
`MatchOutcome` contiene `vulns`, `gaps` e `unverified`.

### Instradamento (`route`)

- Un PURL il cui tipo è in `OSV_PURL_TYPES` va a OSV: `bitnami`, `cargo`,
  `composer`, `cran`, `gem`, `golang`, `hackage`, `hex`, `maven`, `npm`,
  `nuget`, `pub`, `pypi`, `swift`.
- Un PURL di distribuzione va a OSV solo per le coppie (tipo, namespace) in
  `OSV_DISTRO_NAMESPACES`: `deb/debian`, `deb/ubuntu`, `rpm/redhat`,
  `rpm/rocky-linux`, `rpm/suse`.
- Nessun PURL, o qualunque altro tipo di PURL (per esempio `generic`, `github`,
  `conan`, `apk`), va alla NVD.
- Un PURL Debian o Ubuntu senza un qualificatore `upstream` utilizzabile va sia
  a OSV sia alla NVD, perché OSV indicizza quelle distribuzioni per pacchetto
  sorgente.
- `use_nvd` (l'opzione della CLI `--nvd`) invia ogni componente anche alla NVD.

### Host non raggiungibili

Dopo `UNREACHABLE_LIMIT` (3) errori consecutivi di connessione o di timeout, si
rinuncia a una fonte: i suoi componenti rimanenti diventano lacune dell'analisi
senza richiesta. Così una rete che perde pacchetti non blocca un job di CI.

### Deduplicazione (`deduplicate_vulns`)

I risultati sono indicizzati per (nome del componente, ID della CVE). In
un'unione prevale il punteggio CVSS della NVD, prevale la versione corretta di
OSV, prevale la descrizione più lunga, gli intervalli strutturati vengono
mantenuti, e il risultato è `unconfirmed` solo se lo erano entrambe le fonti.
L'output è ordinato per nome del componente e ID della CVE.

### Arricchimento KEV

`kev::fetch_kev_lookup` scarica il feed JSON di CISA KEV e imposta `in_kev` e
`kev_due_date` sui risultati corrispondenti. Una scadenza che non si può
analizzare mantiene comunque la CVE nella mappa (`build_lookup`). Se il catalogo
non si può caricare e ci sono risultati, viene registrata una lacuna per
`(all components)` con fonte `CISA KEV` (`kev_gap`); senza risultati l'analisi
resta completa.

### Componenti non verificati

`unverified_components` elenca i pacchetti binari Debian o Ubuntu per cui OSV è
stato interrogato con un nome che potrebbe non indicizzare, e che non hanno
avuto né risultati né lacune. Non modificano il codice di uscita, ma impediscono
di dichiarare il risultato "pulito" (vedere
[scan-completeness](../concepts/scan-completeness.md)).

### Offline

`match_offline` chiama solo `db::lookup_offline`; vedere
[local-database](local-database.md) e
[offline-mode](../concepts/offline-mode.md).

## Come estenderlo

- Aggiungere un tipo di PURL a `OSV_PURL_TYPES` solo dopo una verifica con l'API
  OSV reale e un pacchetto notoriamente vulnerabile. Il commento nel codice ne
  spiega il costo: un tipo elencato per errore produce falsi risultati puliti;
  un tipo mancante costa solo una ricerca più lenta nella NVD.
- `test_http` (`#[cfg(test)]`) fornisce risposte HTTP predefinite su `127.0.0.1`
  per i test dei client OSV, NVD e KEV; vedere
  [testing-strategy](../concepts/testing-strategy.md).

## Correlati

- [osv-client](osv-client.md)
- [nvd-client](nvd-client.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [data-model](data-model.md)
