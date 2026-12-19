---
title: Client OSV.dev
type: entity
paths:
  - crates/bomscan-core/src/vuln/osv.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, osv, purl]
---

Interroga l'API di OSV.dev (`https://api.osv.dev/v1/query`) per ogni componente
che [vuln-router](vuln-router.md) invia a OSV.

## Dove

`crates/bomscan-core/src/vuln/osv.rs`. Il modulo è `pub(crate)` perché il
database locale e il router riusano alcune delle sue funzioni di supporto.

## Che cosa fa

- `query_batch(components)` restituisce risultati e lacune dell'analisi. Chiama
  `query_batch_at(url, ...)`, che i test puntano verso un server locale.
- Timeout: 10 secondi per la connessione, 30 secondi per richiesta. Il client
  proviene da [http-tls](http-tls.md).
- `build_query` prepara la richiesta:
  - rimuove il qualificatore `distro`, perché OSV lo interpreta come nome di una
    release e risponde "niente" per le grafie che non conosce;
  - riscrive un pacchetto binario Debian o Ubuntu nel suo pacchetto sorgente con
    il qualificatore `upstream` (`to_source_package`); nomi o versioni non
    validi in `upstream` lasciano invariato il PURL;
  - invia una `version` separata solo quando il PURL non ne ha una, perché OSV
    rifiuta con HTTP 400 una versione presente in entrambi i punti.
- Ogni componente viene letto fino all'ultima pagina di risultati, al massimo
  `MAX_PAGES` (10). Un numero di pagine maggiore viene registrato come lacuna
  ("results truncated").
- I risultati letti prima di un errore vengono mantenuti, insieme alla lacuna.
- Lacune senza richiesta: nessun PURL, nessuna versione, oppure OSV non
  raggiungibile (vedere la serie di errori di raggiungibilità in
  [vuln-router](vuln-router.md)).
- `cvss_v3_base_score` calcola un punteggio base CVSS v3 da una stringa
  vettoriale, per gli avvisi che pubblicano solo il vettore.

## Come estenderlo

- Modificare la forma della richiesta in `build_query` e verificarne l'effetto
  con i test unitari nello stesso file e con
  `crates/bomscan-cli/tests/known_answer_live.rs` (dal vivo, ignorato per
  impostazione predefinita).
- Mantenere la regola secondo cui un errore diventa uno `ScanGap`; non
  restituire mai un elenco vuoto per una ricerca non riuscita.

## Correlati

- [vuln-router](vuln-router.md)
- [local-database](local-database.md) (usa la stessa API per `db update`)
- [scan-completeness](../concepts/scan-completeness.md)
