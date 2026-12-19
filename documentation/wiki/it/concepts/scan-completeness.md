---
title: Completezza dell'analisi e lacune dell'analisi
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

## Che cos'è

Uno scanner di vulnerabilità che dice "0 vulnerabilità" dopo una ricerca non
riuscita dà una falsa sicurezza. bomscan tratta come lacuna registrata ogni
ricerca che non ha dato una risposta completa e analizzata, e non presenta mai
come pulito un risultato con una lacuna.

## Come lo usa questo progetto

Tre segnali su `AnalysisReport` (`crates/bomscan-core/src/models.rs`):

| Segnale      | Impostato quando                                                                       | Effetto sul codice di uscita |
| ------------ | -------------------------------------------------------------------------------------- | ---------------------------- |
| `scan_gaps`  | Una ricerca non è riuscita, è stata troncata o non era possibile.                      | Codice di uscita 2           |
| `unverified` | Un pacchetto binario Debian/Ubuntu non aveva risultati né nome del pacchetto sorgente. | Nessuno                      |
| `offline`    | L'analisi ha usato solo il database locale.                                            | Nessuno                      |

Ciascuno dei tre impedisce di dichiarare il risultato pulito: la tabella non
stampa "No issues found." (`can_claim_no_issues` in `report/mod.rs`) e il badge
non è verde (`generate_badge_svg` in `report/badge.rs`).

Separatamente, un singolo risultato può essere `unconfirmed`: la NVD non ha
potuto confermare che questa versione sia interessata. Resta nel rapporto e
viene contato in `AnalysisStats::unconfirmed`.

### Da dove vengono le lacune

- OSV ([osv-client](../entities/osv-client.md)): nessun PURL, nessuna versione,
  errore HTTP, risposta illeggibile, più di 10 pagine di risultati, host non
  raggiungibile.
- NVD ([nvd-client](../entities/nvd-client.md)): nessuna versione, errore HTTP
  dopo i nuovi tentativi, più di 5 pagine di risultati, una risposta senza
  `totalResults`, host non raggiungibile.
- Dopo 3 errori consecutivi di host non raggiungibile si rinuncia a una fonte e
  i suoi componenti rimanenti diventano lacune senza richiesta
  ([vuln-router](../entities/vuln-router.md)).
- CISA KEV: una sola lacuna `(all components)`, solo quando il catalogo non è
  stato caricato e ci sono risultati.

I risultati letti prima di un errore vengono mantenuti accanto alla lacuna, così
che una risposta parziale non possa nascondere una CVE nota.

### Come lo mostrano gli output

- CLI: "Warning: SCAN INCOMPLETE" sullo stderr con al massimo 10 lacune
  (`warn_scan_gaps` in `crates/bomscan-cli/src/main.rs`), codice di uscita 2.
- SARIF: una notifica `error` per ogni lacuna, al massimo 50, più un conteggio;
  una notifica `warning` per i componenti non verificati.
- Badge: in grigio "scan incomplete", "offline scan" o "0 vulns (unverified)".

`db update` segue la stessa regola: un aggiornamento incompleto termina con il
codice 2 e lascia invariato `last_updated`
([local-database](../entities/local-database.md)).

## Correlati

- [data-model](../entities/data-model.md)
- [offline-mode](offline-mode.md)
- [report](../entities/report.md)
- [Guida alla risoluzione dei problemi](../../../Troubleshooting_Guide.it.md)
