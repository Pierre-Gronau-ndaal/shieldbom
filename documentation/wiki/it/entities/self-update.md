---
title: Aggiornamento automatico
type: entity
paths:
  - crates/bomscan-cli/src/updater.rs
  - crates/bomscan-cli/tests/updater_transport.rs
  - crates/bomscan-cli/tests/updater_live.rs
  - crates/bomscan-cli/tests/update_cli.rs
  - crates/bomscan-cli/tests/self_update_is_mandatory.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [self-update, release, checksums]
---

`bomscan --check-update` e `bomscan --self-update`: trovare, scaricare,
verificare e installare una release più recente dall'host delle release su
GitLab.

## Dove

`crates/bomscan-cli/src/updater.rs`, chiamato da `run_update` in
`crates/bomscan-cli/src/main.rs`.

## Che cosa fa

- Host delle release: `https://gitlab.com`, progetto
  `vPierre/ndaal_public_bomscan` (`DEFAULT_HOST`, `REPO_OWNER`, `REPO_NAME`).
- `check()` indica se esiste una release stabile più recente.
  `perform(disabled)` scarica l'asset per il target in esecuzione, verifica il
  suo SHA-256 rispetto a `bomscan-<version>-SHA256SUMS.txt` della stessa release
  e sostituisce l'eseguibile.
- La verifica avviene rispetto a un manifesto dei checksum, non a una firma. La
  documentazione del modulo indica questo limite: chi può riscrivere il binario
  all'origine può riscrivere anche il manifesto.
- Nomi degli asset: `bomscan-<version>-<triple>`, con `.exe` su Windows
  (`asset_name`). `KNOWN_TARGETS` elenca le sei triple delle release.
- Limiti: download di al massimo 64 MiB, file dei checksum di al massimo 64 KiB,
  al massimo 5 reindirizzamenti e solo verso `https` (`redirect_allowed`), 30
  secondi per richiesta e 300 secondi per download.
- Il client HTTP è `bomscan_core::http::blocking_client_builder` (vedere
  [http-tls](http-tls.md)). `check` e `perform` vengono eseguiti su un thread
  del sistema operativo dedicato (`on_own_thread`), perché `reqwest::blocking`
  va in panic all'interno del runtime tokio di `main`.
- `--no-self-update` o un valore vero in `BOMSCAN_NO_SELF_UPDATE` (`1`, `true`,
  `yes`, `on`) rifiuta `--self-update`.

### Codici di uscita

| Codice | Costante                  | Significato                                           |
| ------ | ------------------------- | ----------------------------------------------------- |
| 0      | `EXIT_OK`                 | Già aggiornato, aggiornato, o host non raggiungibile. |
| 1      | `EXIT_UPDATE_FAILED`      | `--self-update` non riuscito; binario invariato.      |
| 3      | `EXIT_DISABLED_BY_POLICY` | `--self-update` rifiutato dalla politica.             |
| 10     | `EXIT_UPDATE_AVAILABLE`   | `--check-update` ha trovato una release più recente.  |

## Come estenderlo

- Le funzioni pure (`asset_name`, `sums_asset_name`, `is_newer`, `pick_latest`,
  `parse_sha256sums`, `env_flag_on`, `self_update_disabled`, `redirect_allowed`)
  hanno test unitari e invarianti proptest.
- `check_with` e `perform_with` ricevono un `HttpClient`; i test in
  `tests/updater_transport.rs` passano un trasporto con risposte predefinite,
  senza rete.
- `tests/updater_live.rs` viene eseguito contro l'host reale ed è ignorato per
  impostazione predefinita.
- `tests/self_update_is_mandatory.rs` smette di compilare se `self_update`
  diventa facoltativo; il modulo non deve mai finire dietro una feature di
  cargo.

## Correlati

- [cli](cli.md)
- [http-tls](http-tls.md)
- [Guida per l'amministratore](../../../Administrator_Guide.it.md)
