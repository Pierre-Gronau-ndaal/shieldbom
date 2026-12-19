---
title: capfs (scritture di file basate su capability)
type: entity
paths:
  - crates/bomscan-core/src/capfs.rs
  - crates/bomscan-core/tests/capfs_boundary.rs
  - crates/bomscan-core/tests/test_path_security.rs
  - crates/bomscan-cli/tests/capfs_cli.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [security, cap-std, filesystem]
---

Ogni file che bomscan scrive passa per un `cap_std::fs::Dir`, quindi un
componente `..`, un percorso assoluto o un collegamento simbolico che porta
fuori dalla directory viene rifiutato invece di essere seguito.

## Dove

`crates/bomscan-core/src/capfs.rs`.

## Che cosa fa

- `open_ambient_dir(path)` è il confine di fiducia e l'unica funzione che chiama
  `cap_std::ambient_authority`. Viene chiamata con una directory indicata
  dall'utente, con la directory corrente (`init`) o con `$HOME` (la cache del
  database).
- `split_output_path(path)` divide un percorso di output della riga di comando
  in directory superiore e nome del file senza toccare il file system. Il nome è
  un unico componente normale; `.`, `..`, le radici e i percorsi vuoti vengono
  rifiutati.
- `open_parent(path)` combina le due funzioni.
- `write_from(dir, name, src, mode)` e `write_bytes(...)` scrivono e
  sincronizzano un file. `WriteMode::CreateNew` fallisce su un file esistente in
  un'unica chiamata di sistema; `WriteMode::Replace` tronca il file.
- `replace_atomically(dir, name, src)` scrive un `cap_tempfile::TempFile`, lo
  sincronizza e lo rinomina sopra `name`.

### Utilizzatori

| Chiamante                 | Chiamata                                    |
| ------------------------- | ------------------------------------------- |
| `bomscan init`            | `CreateNew`, oppure `Replace` con `--force` |
| `scan --badge`            | `open_parent`, `Replace`                    |
| `db export`               | `open_parent`, `Replace`                    |
| `db import`               | `replace_atomically` in `~/.bomscan`        |
| Creazione di `~/.bomscan` | `open_db_dir_in`                            |

Non coperti: SQLite apre `vuln.db` tramite percorso, e lo SBOM indicato sulla
riga di comando viene letto con ambient authority.

## Come estenderlo

- Il nuovo codice che scrive un file deve ricevere un `&Dir` e usare queste
  funzioni.
- `crates/bomscan-core/tests/capfs_boundary.rs` è un controllo su tutti i
  `crates/*/src/**/*.rs`: `std::fs` solo nelle righe con un commento
  `// allow-std-fs: <reason>`, nessuna funzione di scrittura con ambient
  authority, e `ambient_authority` solo in `capfs.rs`.
- Vettori di regressione: `crates/bomscan-core/tests/test_path_security.rs`, i
  casi end-to-end in `crates/bomscan-cli/tests/capfs_cli.rs` e il target di
  fuzzing `crates/bomscan-core/fuzz/fuzz_targets/fuzz_output_path.rs`.

## Correlati

- [local-database](local-database.md)
- [report](report.md)
- [cli](cli.md)
