---
title: Einstiegspunkt der CLI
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

Das Binärprogramm `bomscan`: das Parsen der Argumente, die Befehle `scan`,
`validate`, `db`, `init` und `version` sowie die Exit-Codes.

## Wo

- `crates/bomscan-cli/src/main.rs`: `main`, `run_update` und das Modul
  `commands` mit einer Funktion je Befehl.
- `crates/bomscan-cli/src/cli.rs`: die clap-Definitionen (`Cli`, `Commands`,
  `ScanArgs`, `DbCommands`, `InitArgs`) und ihre Tests.
- `crates/bomscan-cli/src/init.rs`: `bomscan init`.
- `crates/bomscan-cli/src/lib.rs`: das Bibliotheksziel `bomscan_cli`, das `cli`
  und `updater` bereitstellt, damit Tests, Proptest und Fuzz-Ziele sie
  erreichen.
- Das Paket heißt `bomscan`; `Cargo.toml` enthält auch die Metadaten für
  `cargo-binstall`.

## Was es tut

- Der globale Allokator ist `mimalloc` im sicheren Modus. Protokolliert wird mit
  `tracing-subscriber` und Filtern im Stil von `RUST_LOG` (`EnvFilter`).
- `--check-update` und `--self-update` werden zuerst behandelt und beenden den
  Prozess (siehe [self-update](self-update.md)). Ohne Unterbefehl wird die Hilfe
  ausgegeben und das Programm endet mit Exit-Code 2.

### `scan`

1. `--sync` ohne API-Schlüssel ist ein Fehler.
2. Mit `--offline`: Die Datenbank ist `--db PATH`, ohne die Option
   `db::default_db_path()`. Eine Datenbank, die 30 Tage oder älter ist, bricht
   den Scan mit Exit-Code 2 ab, außer mit `--allow-stale`; ab 7 Tagen gibt es
   eine Warnung (`db::staleness_days_of`). `--db` ohne `--offline` ist ein
   clap-Bedienungsfehler (`requires = "offline"`).
3. `parser::parse_sbom`; ein Parse-Fehler oder null Komponenten beenden mit
   Exit-Code 2.
4. Online: `vuln::match_vulnerabilities(components, --nvd)`. Offline:
   `vuln::match_offline_with_path` auf derselben Datenbank. Lücken werden auf
   stderr als "SCAN INCOMPLETE" ausgegeben.
5. `license::check`, dann `AnalysisReport::new(...)` mit den Lücken, dem
   Offline-Kennzeichen und der Liste der ungeprüften Komponenten.
6. `report::render_with_product` im gewählten `--format`. Für `cra` nennt eine
   Warnung fehlende Produktoptionen.
7. Optional `--badge <path>` und `--sync` (POST an `<server>/api/v1/scans` mit
   einem Bearer-Schlüssel; `--server` ist standardmäßig
   `https://api.shieldbom.com`, Umgebungsvariable `BOMSCAN_SERVER_URL`;
   Schlüssel aus `--api-key` oder `BOMSCAN_API_KEY`).
8. Ende mit `AnalysisReport::exit_code(--severity)`; der Standard-Schwellenwert
   ist `medium`.

### Andere Befehle

- `validate <file>`: nur parsen; Exit-Code 0 oder 2.
- `db update | info | export <output> | import <file>`: siehe
  [local-database](local-database.md). Ein unvollständiges `db update` endet mit
  Exit-Code 2.
- `init [--ci github|gitlab|none] [--force] [-y]`: schreibt `bomscan.toml` und
  für `github` `.github/workflows/bomscan.yml`, für `gitlab`
  `gitlab-bomscan.yml`. Die Schreibvorgänge laufen über [capfs](capfs.md) im
  aktuellen Verzeichnis; eine vorhandene Datei ist ohne `--force` ein Fehler.
- `version`: gibt `bomscan <version>` aus.

## Vorbehalte

- `--db` wurde bis f5af823 geparst, aber nie gelesen (arc42-Schuld D1); die
  Tests in `crates/bomscan-cli/tests/offline_db_cli.rs` decken es jetzt ab.

## Wie erweitern

- Eine neue Option kommt in `cli.rs`; die Unit-Tests dort prüfen die
  clap-Definition (`Cli::command().debug_assert()`) und den Hilfetext.
- Ein neuer Befehl braucht eine Variante von `Commands`, einen Match-Zweig in
  `main` und eine Funktion in `commands`.
- End-to-End-Tests der Kommandozeile liegen in `crates/bomscan-cli/tests/`.
- Fuzz-Ziele für den Parser der Kommandozeile und die Update-Hilfen:
  `crates/bomscan-cli/fuzz/fuzz_targets/` (`fuzz_cli_parse`, `fuzz_sha256sums`,
  `fuzz_versions`).

## Verwandte Seiten

- [self-update](self-update.md)
- [report](report.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [Benutzerhandbuch](../../../User_Guide.de.md)
- [REFERENCE.md](../../../../REFERENCE.md)
