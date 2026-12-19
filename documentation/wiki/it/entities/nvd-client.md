---
title: Client NVD
type: entity
paths:
  - crates/bomscan-core/src/vuln/nvd.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, nvd, cpe, rate-limit]
---

Interroga la NVD CVE API 2.0
(`https://services.nvd.nist.gov/rest/json/cves/2.0`) per i componenti a cui OSV
non sa rispondere, e per tutti i componenti con `--nvd`.

## Dove

`crates/bomscan-core/src/vuln/nvd.rs`.

## Che cosa fa

- `query_batch(components)` legge la chiave API da `BOMSCAN_NVD_API_KEY` e la
  invia nell'intestazione `apiKey`. Una chiave vuota o non valida produce un
  avviso e la richiesta parte senza chiave.
- Limite di frequenza: 6500 ms fra le richieste senza chiave, 650 ms con una
  chiave (`DELAY_WITHOUT_KEY`, `DELAY_WITH_KEY`).
- Timeout: 10 secondi per la connessione, 60 secondi per richiesta.
- La richiesta usa `cpeName` quando il componente ha un CPE, altrimenti
  `keywordSearch` con il nome del componente. Entrambi sono parametri della
  query, quindi nomi come `libstdc++` vengono codificati con il
  percent-encoding.
- Un componente senza versione è una lacuna e non viene interrogato.
- Al massimo `MAX_PAGES` (5) pagine di risultati per componente; oltre si ha una
  lacuna per troncamento. Una risposta 200 senza `totalResults` è un errore, non
  "0 risultati".
- Al massimo `MAX_ATTEMPTS` (3) tentativi per pagina per gli errori che si
  possono ripetere: HTTP 429, HTTP 5xx ed errori di trasporto diversi dagli
  errori di decodifica. I testi delle lacune per HTTP 429 e 403 indicano
  `BOMSCAN_NVD_API_KEY`.
- Le CVE con `vulnStatus` "Rejected" vengono scartate (`is_rejected`).
- `affects_component` confronta le configurazioni CPE con la versione del
  componente tramite [version](version.md) e restituisce `Confirmed`,
  `Unconfirmed` o `NotAffected`. I risultati `Unconfirmed` vengono mantenuti con
  `unconfirmed = true`: nessun dato di configurazione (frequente con "Awaiting
  Analysis"), oppure un limite di versione che non si può analizzare.
- I testi delle lacune omettono l'URL della richiesta (`describe_error`), così
  che le stringhe dello SBOM non vengano riprodotte nei rapporti.

## Come estenderlo

- `query_batch_at(url, headers, delay, components)` è il punto di aggancio per i
  test: i test passano un server locale e un ritardo pari a zero.
- La corrispondenza dei prodotti (`cpe_matches_component`, `best_product_match`)
  usa `fuzzy_vendor_match` e `NVD_NAME_SUFFIXES` di
  `crates/bomscan-core/src/version.rs`.

## Correlati

- [vuln-router](vuln-router.md)
- [version](version.md)
- [scan-completeness](../concepts/scan-completeness.md)
