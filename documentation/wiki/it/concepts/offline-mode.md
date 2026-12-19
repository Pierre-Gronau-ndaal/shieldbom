---
title: Modalità offline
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

## Che cos'è

`bomscan scan --offline` confronta i componenti solo con l'istantanea SQLite
locale, per gli host senza accesso alla rete.

## Come lo usa questo progetto

- `commands::scan` chiama `vuln::match_offline_with_path`, che chiama
  `db::lookup_offline_with_path`
  ([local-database](../entities/local-database.md)). Il database è `--db PATH`,
  oppure `~/.bomscan/vuln.db` senza l'opzione; il controllo dell'età legge lo
  stesso file.
- Non viene inviata alcuna richiesta a OSV, NVD o CISA KEV, quindi `in_kev` non
  viene mai impostato.
- Il percorso offline non registra lacune dell'analisi. Un componente per cui
  l'istantanea non ha dati non viene segnalato. Per questo un'analisi offline,
  di per sé, non dà il codice di uscita 2; invece `AnalysisReport::offline` è
  vero, la tabella non stampa "No issues found." e il badge mostra in grigio
  "offline scan" (vedere [scan-completeness](scan-completeness.md)).
- La CLI stampa una nota secondo cui è stata consultata solo l'istantanea
  locale.
- Età dei dati (`db::staleness_days`): a 30 giorni o più l'analisi si ferma con
  il codice di uscita 2, a meno di `--allow-stale`; a 7 giorni o più compare un
  avviso.
- L'istantanea copre solo i 16 pacchetti iniziali che `db update` scarica; la
  [Guida per l'utente](../../../User_Guide.it.md) avverte che un'analisi offline
  trova meno vulnerabilità di un'analisi online.

### Workflow isolato dalla rete

Dal commento di documentazione di `db::export`:

1. Su una macchina connessa: `bomscan db update`.
2. `bomscan db export vuln-db.sqlite`.
3. Spostare il file sulla macchina isolata dalla rete.
4. `bomscan db import vuln-db.sqlite` (convalidato, poi sostituito in modo
   atomico).

Un file con una versione dello schema più recente di quella del bomscan in
esecuzione viene rifiutato; uno più vecchio (bomscan 0.3.8 e precedenti) viene
letto senza migrazione.

### Test

`crates/bomscan-cli/tests/offline_db_cli.rs` esegue il binario reale con una
`$HOME` privata: verifica della versione dello schema, un database 0.3.8 e la
corrispondenza per PURL. `crates/bomscan-core/tests/db_home.rs` copre i punti di
ingresso della libreria basati su `$HOME`.

## Correlati

- [local-database](../entities/local-database.md)
- [cli](../entities/cli.md)
- [Guida per l'amministratore](../../../Administrator_Guide.it.md)
