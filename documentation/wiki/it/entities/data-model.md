---
title: Modello dei dati ed errori
type: entity
paths:
  - crates/bomscan-core/src/models.rs
  - crates/bomscan-core/src/errors.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [models, exit-codes, errors]
---

I tipi comuni che passano dal parser alla ricerca delle vulnerabilità fino ai
rapporti, e la regola dei codici di uscita.

## Dove

- `crates/bomscan-core/src/models.rs`: tutti i tipi di dati.
- `crates/bomscan-core/src/errors.rs`: `BomscanError`.

## Che cosa fa

- `Component`: nome, versione, fornitore, CPE, PURL, licenze, hash e il
  `SourceFormat` di provenienza. `ParsedSbom` è il formato rilevato più l'elenco
  dei componenti.
- `VulnMatch`: un risultato per un componente. Oltre all'ID della CVE, alla
  gravità, al punteggio CVSS e alla versione corretta contiene `in_kev` e
  `kev_due_date` (CISA KEV) e `unconfirmed` (la NVD non ha potuto confermare che
  questa versione sia interessata; vedere [nvd-client](nvd-client.md)).
- `Severity::from_cvss`: da 9.0 in su è Critical, da 7.0 High, da 4.0 Medium,
  sopra 0 Low, altrimenti None. `Unknown` viene ordinato più in alto.
- `VulnSource`: `Nvd`, `Osv` o `LocalDb`.
- `AnalysisReport`: il risultato di un'analisi. Accanto ai risultati contiene
  `scan_gaps`, `offline` e `unverified`, i tre campi che decidono se ci si può
  fidare di un risultato pulito (vedere
  [scan-completeness](../concepts/scan-completeness.md)).
- `ScanGap`: una ricerca che non ha prodotto una risposta affidabile
  (componente, versione, fonte, motivo). `ScanGap::ALL_COMPONENTS` è
  `(all components)`.

### Codici di uscita

`AnalysisReport::exit_code(threshold)`:

| Codice | Significato                                                          |
| ------ | -------------------------------------------------------------------- |
| 2      | Almeno una lacuna dell'analisi. Ha la precedenza su tutto il resto.  |
| 1      | Un risultato pari o superiore alla soglia, o un problema di licenza. |
| 0      | Nessuno dei due casi precedenti.                                     |

La CLI termina con 2 anche per un errore di analisi del file, uno SBOM senza
componenti e un database offline troppo vecchio (vedere [cli](cli.md)).

### Errori

`BomscanError` ha otto varianti (`UnsupportedFormat`, `ParseError`,
`DatabaseError`, `NetworkError`, `FileNotFound`, `InputTooLarge`,
`TooManyComponents`, `MaliciousXml`). Il loro testo `Display` fa parte
dell'output della CLI; il test unitario `display_text_is_stable` lo fissa.

## Come estenderlo

- Un nuovo campo di `AnalysisReport` o `VulnMatch` che il JSON più vecchio non
  contiene richiede `#[serde(default)]`, come per `scan_gaps`, `offline`,
  `unverified` e `unconfirmed`.
- Una modifica alla regola dei codici di uscita modifica il contratto con la CI
  descritto nella [Guida per l'utente](../../../User_Guide.it.md); aggiornare
  entrambi.

## Correlati

- [scan-completeness](../concepts/scan-completeness.md)
- [report](report.md)
- [parser](parser.md)
