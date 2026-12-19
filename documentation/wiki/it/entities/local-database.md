---
title: Database locale delle vulnerabilità
type: entity
paths:
  - crates/bomscan-core/src/db/mod.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [db, sqlite, offline, schema]
---

L'istantanea SQLite in `~/.bomscan/vuln.db` che `bomscan db` gestisce e che
`scan --offline` legge.

## Dove

`crates/bomscan-core/src/db/mod.rs`. Punti di ingresso pubblici:
`default_db_path`, `update`, `info`, `staleness_days`, `export`, `import`,
`lookup_offline`, `lookup_offline_with_path` e `SCHEMA_VERSION`.

## Che cosa fa

### Posizione

`default_db_path` è `$HOME/.bomscan/vuln.db`; fallisce quando `HOME` non è
impostata. La directory viene creata tramite [capfs](capfs.md) (`open_db_dir`).
SQLite apre poi il file tramite percorso, perché `rusqlite` non può ricevere un
`cap_std::Dir`. Ogni connessione attende un lock fino a 30 secondi
(`BUSY_TIMEOUT`).

### Versione dello schema 2

La versione è conservata in `PRAGMA user_version`:

| Versione | Significato                                                               |
| -------- | ------------------------------------------------------------------------- |
| 0        | Nessuna versione registrata: bomscan 0.3.8 e precedenti, o un file nuovo. |
| 1        | Mai scritta; riservata alla struttura senza versione.                     |
| 2        | Aggiunge la colonna `ranges` e la tabella `coverage`.                     |

Un database con una versione più alta viene rifiutato (`check_schema_version`).
`init_schema` crea o migra lo schema in un'unica transazione. I lettori
(`open_db_read`) non migrano: un database più vecchio viene letto così com'è, e
`lookup_offline_with_path` usa un valore `ranges` vuoto quando la colonna manca.

Tabelle: `vulnerabilities` (univoca su `id` e `purl`), `metadata` (chiave e
valore, per esempio `last_updated`) e `coverage` (una riga per pacchetto
iniziale: ultimo successo, ultimo tentativo, ultimo errore).

### `update`

- Interroga OSV.dev per ciascuno dei 16 `SEED_PACKAGES` (pacchetti Cargo, PyPI,
  npm, Maven e Go), ognuno fino all'ultima pagina di risultati, al massimo
  `MAX_PAGES` (10).
- Scrive avvisi, righe di copertura e metadati in un'unica transazione
  (`store_update`).
- `last_updated` avanza solo quando ogni pacchetto è stato scaricato per intero,
  così che un aggiornamento incompleto non azzeri il controllo dell'età dei
  dati.
- Restituisce `UpdateReport`; `is_complete()` è falso quando un pacchetto non è
  riuscito. La CLI termina allora con il codice 2.

### `info`, `staleness_days`

`info` stampa la posizione, i conteggi e un riepilogo della copertura ("N of M
fetched completely in the last attempt" e i pacchetti non riusciti).
`staleness_days` restituisce l'età di `last_updated` in giorni, oppure `None`.

### `export`, `import`

- `export(output)` copia il database tramite una capability per la directory di
  output (`capfs::open_parent`, `WriteMode::Replace`).
- `import(source)` verifica che il file sia un database SQLite con una versione
  dello schema leggibile e le tabelle attese (`validate_bomscan_db`), poi
  sostituisce `vuln.db` in modo atomico (`capfs::replace_atomically`).
  Un'analisi in esecuzione nello stesso momento vede il file vecchio o quello
  nuovo, mai una copia parziale.

### Ricerca offline

- Un componente con un PURL corrisponde alle righe il cui `purl` è uguale al
  PURL del pacchetto (in minuscolo) o inizia con esso seguito da `@`, `?` o `#`.
  Non è una corrispondenza per prefisso con `LIKE`, quindi `pkg:cargo/serde` non
  corrisponde a `pkg:cargo/serde_json`.
- I nomi PyPI vengono normalizzati come prevede PEP 503 (`match_key`).
- Solo un componente senza PURL ripiega sul nome del pacchetto.
- `is_version_affected` decide per ogni riga: una versione presente nell'elenco
  è interessata; una versione all'interno di un intervallo `SEMVER` o
  `ECOSYSTEM` è interessata; "non interessata" richiede un elenco di versioni o
  intervalli `SEMVER` che escludono tutti la versione. Gli intervalli
  `ECOSYSTEM` non escludono mai una versione. Tutto il resto viene segnalato.
- `range_contains` percorre gli eventi OSV: `introduced` apre, `fixed` chiude
  (escluso), `last_affected` chiude (incluso).

## Come estenderlo

- Una modifica dello schema richiede un nuovo `SCHEMA_VERSION`, un passo di
  migrazione in `init_schema` e un percorso di lettura per i file più vecchi in
  `lookup_offline_with_path`.
- Le funzioni che leggono `$HOME` sono testate in
  `crates/bomscan-core/tests/db_home.rs` (un test per binario, perché `HOME`
  vale per l'intero processo); le varianti basate sul percorso (`info_at`,
  `staleness_days_at`, `open_db_dir_in`) portano i test unitari.

## Correlati

- [offline-mode](../concepts/offline-mode.md)
- [osv-client](osv-client.md)
- [capfs](capfs.md)
- [Guida per l'amministratore](../../../Administrator_Guide.it.md)
