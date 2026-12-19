---
title: capfs (Capability-basierte Dateischreibvorgänge)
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

Jede Datei, die bomscan schreibt, läuft über ein `cap_std::fs::Dir`. Eine
Komponente `..`, ein absoluter Pfad oder ein symbolischer Link, der aus dem
Verzeichnis herausführt, wird deshalb abgelehnt statt verfolgt.

## Wo

`crates/bomscan-core/src/capfs.rs`.

## Was es tut

- `open_ambient_dir(path)` ist die Vertrauensgrenze und die einzige Funktion,
  die `cap_std::ambient_authority` aufruft. Sie wird mit einem Verzeichnis
  aufgerufen, das der Benutzer genannt hat, mit dem aktuellen Verzeichnis
  (`init`) oder mit `$HOME` (der Datenbank-Cache).
- `split_output_path(path)` teilt einen Ausgabepfad der Kommandozeile in
  übergeordnetes Verzeichnis und Dateinamen, ohne das Dateisystem zu berühren.
  Der Name ist eine einzige normale Komponente; `.`, `..`, Wurzeln und leere
  Pfade werden abgelehnt.
- `open_parent(path)` verbindet beides.
- `write_from(dir, name, src, mode)` und `write_bytes(...)` schreiben eine Datei
  und synchronisieren sie. `WriteMode::CreateNew` scheitert in einem einzigen
  Systemaufruf an einer vorhandenen Datei; `WriteMode::Replace` kürzt sie.
- `replace_atomically(dir, name, src)` schreibt ein `cap_tempfile::TempFile`,
  synchronisiert es und benennt es über `name` um.

### Nutzer

| Aufrufer                 | Aufruf                                    |
| ------------------------ | ----------------------------------------- |
| `bomscan init`           | `CreateNew`, oder `Replace` mit `--force` |
| `scan --badge`           | `open_parent`, `Replace`                  |
| `db export`              | `open_parent`, `Replace`                  |
| `db import`              | `replace_atomically` in `~/.bomscan`      |
| Anlegen von `~/.bomscan` | `open_db_dir_in`                          |

Nicht abgedeckt: SQLite öffnet `vuln.db` über den Pfad, und das auf der
Kommandozeile angegebene SBOM wird mit Ambient Authority gelesen.

## Wie erweitern

- Neuer Code, der eine Datei schreibt, muss ein `&Dir` nehmen und diese
  Funktionen nutzen.
- `crates/bomscan-core/tests/capfs_boundary.rs` ist ein Gate über jede
  `crates/*/src/**/*.rs`: `std::fs` nur in Zeilen mit einem Kommentar
  `// allow-std-fs: <reason>`, keine Schreibhilfen mit Ambient Authority und
  `ambient_authority` nur in `capfs.rs`.
- Regressionsvektoren: `crates/bomscan-core/tests/test_path_security.rs`,
  End-to-End-Fälle in `crates/bomscan-cli/tests/capfs_cli.rs` und das Fuzz-Ziel
  `crates/bomscan-core/fuzz/fuzz_targets/fuzz_output_path.rs`.

## Verwandte Seiten

- [local-database](local-database.md)
- [report](report.md)
- [cli](cli.md)
