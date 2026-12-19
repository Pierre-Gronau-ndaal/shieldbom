---
title: Punto di ingresso della CLI
type: entity
paths:
  - crates/bomscan-cli/src/main.rs
  - crates/bomscan-cli/src/cli.rs
  - crates/bomscan-cli/src/init.rs
  - crates/bomscan-cli/src/lib.rs
  - crates/bomscan-cli/Cargo.toml
status: current
verified_commit: f5af823
created: 2026-12-19
updated: 2026-12-19
tags: [cli, clap, scan, init]
---

Il binario `bomscan`: l'analisi degli argomenti, i comandi `scan`, `validate`,
`db`, `init` e `version`, e i codici di uscita.

## Dove

- `crates/bomscan-cli/src/main.rs`: `main`, `run_update` e il modulo `commands`
  con una funzione per comando.
- `crates/bomscan-cli/src/cli.rs`: le definizioni clap (`Cli`, `Commands`,
  `ScanArgs`, `DbCommands`, `InitArgs`) e i loro test.
- `crates/bomscan-cli/src/init.rs`: `bomscan init`.
- `crates/bomscan-cli/src/lib.rs`: il target di libreria `bomscan_cli`, che
  espone `cli` e `updater`, così che test, proptest e target di fuzzing possano
  raggiungerli.
- Il pacchetto si chiama `bomscan`; `Cargo.toml` contiene anche i metadati per
  `cargo-binstall`.

## Che cosa fa

- L'allocatore globale è `mimalloc` in modalità sicura. Il logging usa
  `tracing-subscriber` con filtri nello stile di `RUST_LOG` (`EnvFilter`).
- `--check-update` e `--self-update` vengono gestiti per primi e terminano il
  processo (vedere [self-update](self-update.md)). Senza sottocomando viene
  stampato l'aiuto e il codice di uscita è 2.

### `scan`

1. `--sync` senza chiave API è un errore.
2. Con `--offline`: il database è `--db PATH`, oppure `db::default_db_path()`
   senza l'opzione. Un database di 30 giorni o più ferma l'analisi con il codice
   di uscita 2, a meno che sia indicato `--allow-stale`; a 7 giorni o più
   compare un avviso (`db::staleness_days_of`). `--db` senza `--offline` è un
   errore di utilizzo di clap (`requires = "offline"`).
3. `parser::parse_sbom`; un errore di analisi o zero componenti terminano con il
   codice 2.
4. Online: `vuln::match_vulnerabilities(components, --nvd)`. Offline:
   `vuln::match_offline_with_path` sullo stesso database. Le lacune vengono
   stampate sullo stderr come "SCAN INCOMPLETE".
5. `license::check`, poi `AnalysisReport::new(...)` con le lacune, l'indicatore
   offline e l'elenco dei componenti non verificati.
6. `report::render_with_product` nel `--format` scelto. Per `cra` un avviso
   indica le opzioni di prodotto mancanti.
7. Facoltativi `--badge <path>` e `--sync` (POST verso `<server>/api/v1/scans`
   con una chiave Bearer; `--server` vale per impostazione predefinita
   `https://api.shieldbom.com`, variabile d'ambiente `BOMSCAN_SERVER_URL`;
   chiave da `--api-key` o `BOMSCAN_API_KEY`).
8. Uscita con `AnalysisReport::exit_code(--severity)`; la soglia predefinita è
   `medium`.

### Altri comandi

- `validate <file>`: solo analisi del file; uscita 0 o 2.
- `db update | info | export <output> | import <file>`: vedere
  [local-database](local-database.md). Un `db update` incompleto termina con il
  codice 2.
- `init [--ci github|gitlab|none] [--force] [-y]`: scrive `bomscan.toml` e, per
  `github`, `.github/workflows/bomscan.yml`, per `gitlab`, `gitlab-bomscan.yml`.
  Le scritture passano per [capfs](capfs.md) nella directory corrente; un file
  esistente è un errore senza `--force`.
- `version`: stampa `bomscan <version>`.

## Avvertenze

- `--db` veniva analizzato ma mai letto fino a f5af823 (debito arc42 D1); i test
  in `crates/bomscan-cli/tests/offline_db_cli.rs` ora lo coprono.

## Come estenderlo

- Una nuova opzione va in `cli.rs`; i test unitari in quel file verificano la
  definizione clap (`Cli::command().debug_assert()`) e il testo dell'aiuto.
- Un nuovo comando richiede una variante di `Commands`, un ramo del match in
  `main` e una funzione in `commands`.
- I test end-to-end della riga di comando si trovano in
  `crates/bomscan-cli/tests/`.
- Target di fuzzing per il parser della riga di comando e per le funzioni di
  aggiornamento: `crates/bomscan-cli/fuzz/fuzz_targets/` (`fuzz_cli_parse`,
  `fuzz_sha256sums`, `fuzz_versions`).

## Correlati

- [self-update](self-update.md)
- [report](report.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [Guida per l'utente](../../../User_Guide.it.md)
- [REFERENCE.md](../../../../REFERENCE.md)
