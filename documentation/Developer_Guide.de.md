# bomscan-Entwicklerhandbuch

Dieses Handbuch richtet sich an alle, die den Quellcode von bomscan ändern. Es
beschreibt den Aufbau des Workspace, die Code-Konventionen, die
Entwurfsprinzipien und jede Testebene dieses Repositorys, jeweils mit den
genauen Befehlen zum Ausführen.

## Architekturüberblick

bomscan ist ein Rust-Workspace mit drei Mitglieds-Crates. Die Datei `Cargo.toml`
im Wurzelverzeichnis legt die gemeinsame Version (0.3.9), die Edition (2021),
die Lizenz und alle Abhängigkeitsversionen in `[workspace.dependencies]` fest.
Die Mitglieds-Crates erben sie mit `workspace = true`.

| Crate            | Pfad                    | Art        | Verantwortung                                                                                                                                             |
| ---------------- | ----------------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `bomscan-core`   | `crates/bomscan-core`   | Bibliothek | SBOM-Parser (SPDX JSON und Tag-Value, CycloneDX JSON und XML), Schwachstellenabgleich (OSV.dev, NVD, CISA KEV), Lizenzprüfung, Berichte, lokale Datenbank |
| `bomscan`        | `crates/bomscan-cli`    | Binärdatei | Die Kommandozeile `bomscan`: `scan`, `validate`, `db`, `init` und `version`                                                                               |
| `bomscan-server` | `crates/bomscan-server` | Binärdatei | Die axum-HTTP-API, die Scan-Berichte pro Konto in SQLite speichert; nicht auf crates.io veröffentlicht                                                    |

### Crate-Grenzen

- `bomscan-core` enthält die gesamte Fachlogik. Die Module sind `parser`, `vuln`
  (`osv`, `nvd`, `kev`), `license`, `version`, `report` (Tabelle, JSON, SARIF,
  HTML, EU-CRA-Bericht und Badge), `db`, `models`, `errors` und `http`.
- `bomscan-core` hat ein optionales Feature, `cli` (standardmäßig aktiv). Es
  leitet nur `clap::ValueEnum` für das Ausgabeformat der Berichte ab. Die
  Fuzz-Crates binden die Bibliothek mit `default-features = false` ein.
- `bomscan` (die CLI) verarbeitet die Argumente in `src/cli.rs`, erzeugt das
  Projektgerüst in `src/init.rs` und ruft `bomscan-core` aus `src/main.rs` auf.
  Sie enthält keine Parser- oder Abgleichslogik.
- `bomscan-server` verwendet aus `bomscan-core` nur den Typ
  `models::AnalysisReport`. Die Routen liegen in `src/routes/` (`auth.rs`,
  `scans.rs`, `mod.rs`), die Speicherung in `src/db.rs` und die Fehlerabbildung
  in `src/errors.rs`.
- Jede ausgehende HTTPS-Anfrage läuft über `bomscan-core/src/http.rs`.

Die Fuzz-Ziele liegen in drei eigenen Cargo-Workspaces unter
`crates/bomscan-core/`: `fuzz/` (cargo-fuzz), `hfuzz/` (honggfuzz) und `afl/`
(AFL++). Jeder hat ein eigenes `Cargo.lock`, damit Fuzzing-Abhängigkeiten nie in
den Haupt-Workspace gelangen.

### Weitere Architekturdokumentation

Die vollständige Architekturbeschreibung mit Kontext-, Baustein-, Laufzeit- und
Verteilungssicht steht in der [arc42-Dokumentation](arc42/en/).

## Entwurfsprinzipien

Die folgenden Prinzipien sind im Code erkennbar. Bei Änderungen sind sie
beizubehalten.

- **Begrenzte Eingabe.** Die Parser weisen eine SBOM-Datei über 50 MiB vor dem
  Lesen ab, ebenso eine SBOM mit mehr als 100 000 Komponenten. Der Server
  begrenzt die Seitengröße von Scan-Listen.
- **Bereinigte Ausgabe.** Jeder Parser leitet Komponentennamen durch
  `sanitize_component_name`, das Path-Traversal-Sequenzen entfernt. Die
  Fuzz-Rümpfe prüfen diese Invariante.
- **Ein Fuzz-Rumpf pro Parser.** `bomscan_core::parser::fuzz_drive` enthält eine
  Funktion pro Parser. Alle vier Fuzz-Engines und die Proptest-Suite rufen
  dieselbe Funktion auf.
- **Festgelegtes Vertrauen.** Die HTTP-Clients verwenden rustls mit dem Provider
  `ring` und vertrauen nur den in die Binärdatei eingebauten
  Mozilla-Wurzelzertifikaten. Der Zertifikatsspeicher des Betriebssystems wird
  nicht verwendet.
- **Schreiben über Capabilities.** Jede Datei, die bomscan schreibt, läuft über
  ein `cap_std::fs::Dir` aus `bomscan_core::capfs`. Nur
  `capfs::open_ambient_dir` nutzt die Umgebungsberechtigung (ambient authority);
  alles darunter erhält ein `&Dir`, deshalb wird ein Pfad mit `..` oder ein
  symbolischer Link aus dem Verzeichnis heraus abgewiesen. Neue Dateien über
  `capfs` schreiben, nicht über `std::fs`. SQLite öffnet `vuln.db` weiterhin
  über den Pfad. Der Test `crates/bomscan-core/tests/capfs_boundary.rs` schlägt
  fehl bei einer neuen Verwendung von `std::fs` ohne Kommentar
  `// allow-std-fs: <Grund>`, bei einem Schreibzugriff mit Umgebungsberechtigung
  und bei `ambient_authority` außerhalb von `capfs.rs`
  (skills/rust-path-security).
- **Gehärtete Binärdateien.** Das Release-Profil nutzt Fat LTO, eine
  Codegen-Unit, `panic = "abort"` und `overflow-checks = true`. Beide
  Binärdateien nutzen mimalloc im Secure-Modus als globalen Allokator.
  Linux-Ziele erhalten PIE, Full RELRO und einen nicht ausführbaren Stack aus
  `.cargo/config.toml`.
- **Nachweis statt Konfiguration.** Einem Härtungs-Flag wird erst vertraut, wenn
  eine Prüfung der gebauten Binärdatei es bestätigt
  (`scripts/verify_elf_hardening.sh`).
- **Standardmäßig offline.** `cargo test` greift nicht auf das Netz zu. Tests,
  die Live-Dienste abfragen, sind mit `#[ignore]` markiert und laufen nur auf
  Anforderung.

## Code-Konventionen

### Formatierung und Linting

Das Repository hat weder `rustfmt.toml` noch `clippy.toml`. Es gelten der
Standardstil von rustfmt und der Standard-Lint-Satz von Clippy. Die CI lehnt
jede Clippy-Warnung ab.

Vor jedem Commit diese Befehle im Wurzelverzeichnis des Repositorys ausführen:

```bash
cargo fmt --check
```

```bash
cargo clippy -- -D warnings
```

### Lint-Konfiguration

Die Wurzel-`Cargo.toml` hat keine Tabelle `[workspace.lints]`. Die einzige
Lint-Einstellung steht in `crates/bomscan-core/Cargo.toml`: Sie deklariert
`cfg(kani)` als erwartete Konfiguration, damit die Kani-Beweis-Harnesses keine
Warnung `unexpected_cfgs` auslösen.

### Code-Stil

`CONTRIBUTING.md` legt diese Regeln fest:

- Die üblichen Rust-Konventionen einhalten; `cargo fmt` erzwingt die
  Formatierung.
- Funktionen fokussiert und klein halten.
- Explizite Fehlerbehandlung statt `.unwrap()` bevorzugen.
- Öffentliche APIs mit Doc-Kommentaren versehen.

### Pre-Commit-Hook

Das Repository liefert einen Git-Pre-Commit-Hook in `.githooks/pre-commit`. In
der ersten Phase repariert er, was sich reparieren lässt: `cargo fmt --all`,
`cargo clippy --fix`, `cargo update --workspace` und, falls installiert,
`lineguard --fix`. In der zweiten Phase bricht er den Commit beim ersten Fehler
dieser Prüfungen ab: typos, lineguard, lintscout, `cargo fmt --all --check`,
`cargo check`, `cargo clippy` mit `-D warnings`, `cargo test --all-targets`,
`cargo test --doc` und `cargo doc --no-deps`. `.githooks/hooks.env` setzt
`RUST_LINTSCOUT_PATH=crates`.

Zum Aktivieren des Hooks im eigenen Klon:

1. Die Komponenten rustfmt und Clippy installieren.

   ```bash
   rustup component add rustfmt clippy
   ```

2. Git auf das versionierte Hook-Verzeichnis verweisen.

   ```bash
   git config core.hooksPath .githooks
   ```

3. Optional: `typos`, `lineguard` und `lintscout` installieren. Der Hook
   überspringt `lineguard` und `lintscout`, wenn sie nicht installiert sind.

Zum Überspringen des Hooks für einen Commit `SKIP_RUST_HOOKS=1` setzen. Der Kopf
von `.githooks/pre-commit` listet alle weiteren Einstellungen auf.

### Abhängigkeitsprüfung

`deny.toml` konfiguriert die Prüfungen `advisories` und `bans` von `cargo deny`.
Kein CI-Job führt sie aus; vor einem Release ausführen:

```bash
cargo deny check advisories bans
```

## Testebenen

| Ebene                        | Werkzeug                  | Ort                                           | Läuft in der CI                      |
| ---------------------------- | ------------------------- | --------------------------------------------- | ------------------------------------ |
| Unit- und Integrationstests  | `cargo test`              | alle Crates                                   | `ci.yml`, jeder Push und PR          |
| Eigenschaftsbasierte Tests   | proptest                  | `crates/bomscan-core/tests/`                  | `ci.yml`; langer Lauf nächtlich      |
| Live-Known-Answer-Tests      | `cargo test -- --ignored` | `crates/bomscan-cli/tests/`                   | nein                                 |
| Fuzzing (libFuzzer)          | cargo-fuzz                | `crates/bomscan-core/fuzz/`                   | `deep-testing.yml`, nächtlich        |
| Fuzzing (honggfuzz)          | cargo-hongg               | `crates/bomscan-core/hfuzz/`                  | `deep-testing.yml`, nur Build        |
| Fuzzing (AFL++)              | cargo-afl                 | `crates/bomscan-core/afl/`                    | `deep-testing.yml`, nur Build        |
| Fuzzing (test-fuzz)          | cargo-test-fuzz 8.1.1     | `parser::fuzz_drive::tf_*`                    | `deep-testing.yml`, 60 s pro Ziel    |
| Model Checking               | Kani 0.68.0               | `version.rs`, Modul `proofs`                  | `deep-testing.yml`, nächtlich        |
| Undefiniertes Verhalten      | Miri                      | reine Module von `bomscan-core`               | `deep-testing.yml`, nächtlich        |
| Mutationstests               | cargo-mutants             | `bomscan-core`                                | `deep-testing.yml`, Untergrenze 90 % |
| Benchmarks                   | criterion                 | `crates/bomscan-core/benches/sbom.rs`         | nein                                 |
| HTTP-API-Vertrag             | Bruno                     | `test/bruno/`                                 | `ci.yml`                             |
| Berichtsdarstellung und a11y | Playwright mit axe-core   | `test/playwright/`                            | `ci.yml`                             |
| Shell-Skripte                | bash -n, ShellCheck, bats | `scripts/`, `test/bruno/`, `test/playwright/` | `ci.yml`                             |
| Härtung der Binärdateien     | `verify_elf_hardening.sh` | `scripts/`                                    | `ci.yml` und `release.yml`           |

`deep-testing.yml` läuft jede Nacht um 02:17 UTC und bei manuellem Start.

[Die Testsequenzen](Test_Sequences.de.md) nennen für jede Ebene die ausführbaren
Befehle, das Bestehenskriterium und den aktuellen Bestand.

## Unit-, Integrations- und Eigenschaftstests ausführen

1. Alle Tests aller Ziele im Workspace ausführen.

   ```bash
   cargo test --workspace --all-targets
   ```

2. Die Dokumentationstests ausführen.

   ```bash
   cargo test --workspace --doc
   ```

Die Proptest-Suites laufen im normalen Lauf mit 512 oder 1 024 Fällen. Für den
langen Lauf des nächtlichen Jobs `PROPTEST_CASES` setzen:

```bash
PROPTEST_CASES=4096 cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
```

### Tests für Code, der das Netzwerk oder `$HOME` nutzt

Die Unit-Tests laufen offline. Drei Konventionen halten den Code, der mit
OSV.dev, NVD, CISA KEV oder der lokalen Datenbank spricht, ohne Netzwerk
testbar:

- Jeder Client hat eine private Funktion, die die Adresse als Parameter nimmt:
  `osv::query_batch_at`, `nvd::query_batch_at` (dazu die Request-Header und die
  Pause zwischen den Requests) und `kev::fetch_kev_lookup_at`. Die öffentliche
  Funktion übergibt nur die echte Adresse. Die Tests rufen die `*_at`-Funktion
  auf.
- `vuln::test_http` (nur in Test-Builds) enthält `serve`, das je Verbindung auf
  `127.0.0.1` eine vorbereitete HTTP-Antwort liefert und danach nicht mehr
  lauscht, `response`, das eine solche Antwort baut, und `block_on`. Ein Test
  für Paging, einen Wiederholungsversuch oder einen Fehler gibt `serve` die
  Folge der Antworten, die er braucht. Eine Adresse, an der nichts lauscht,
  ergibt einen Verbindungsfehler.
- Die Datenbankfunktionen, die `$HOME` lesen (`default_db_path`, `import`,
  `export`, `info`, `staleness_days`, `lookup_offline`), werden in
  `crates/bomscan-core/tests/db_home.rs` getestet. `$HOME` gilt für den ganzen
  Prozess, deshalb enthält diese Datei einen einzigen Test; dort keinen zweiten
  hinzufügen.

Die Berichtsschreiber schreiben in einen `std::io::Write`.
`report::write_report` nimmt die Ausgabe und den Fehlerstrom entgegen, so
rendert ein Test einen Bericht in zwei Puffer. `render_with_product` übergibt
stdout und stderr. Die Übersteuerung von `colored` ist global; ein Test, der sie
setzt, nimmt die Sperre `COLOUR` in `report::tests`.

### Live-Known-Answer-Tests

Die Known-Answer-Tests in `crates/bomscan-cli/tests/known_answer_live.rs`
scannen kleine SBOMs gegen die Live-Dienste OSV.dev, NVD und CISA KEV. Sie
prüfen, ob bestimmte CVEs gemeldet werden oder nicht.

**NOTICE:** Diese Tests senden die Komponentennamen und -versionen der
Test-SBOMs an externe Dienste. Sie nur auf einem Host ausführen, der diese
Dienste erreichen darf.

```bash
cargo test -p bomscan --test known_answer_live -- --ignored --test-threads=1
```

## Fuzz-Engines ausführen

Alle vier Engines fuzzen dieselben vier Parser-Ziele: `cyclonedx_json`,
`cyclonedx_xml`, `spdx_json` und `spdx_tag_value`. Der Seed-Korpus liegt in
`crates/bomscan-core/fuzz/corpus/fuzz_<target>/`. Die CI-Jobs der Fuzz-Engines
verwenden die Nightly-Toolchain.

### cargo-fuzz (libFuzzer)

1. cargo-fuzz installieren.

   ```bash
   cargo install cargo-fuzz --locked
   ```

2. In das Core-Crate wechseln.

   ```bash
   cd crates/bomscan-core
   ```

3. Ein Ziel für eine feste Zeit fuzzen. Dieses Beispiel läuft 60 Sekunden.

   ```bash
   cargo +nightly fuzz run fuzz_cyclonedx_json -- -max_total_time=60
   ```

Ein Absturz landet in `crates/bomscan-core/fuzz/artifacts/`. Der nächtliche Job
fuzzt jedes Ziel 15 Minuten lang.

### honggfuzz

1. Die Systembibliotheken installieren (Paketnamen für Debian und Ubuntu).

   ```bash
   sudo apt-get install -y binutils-dev libunwind-dev
   ```

2. cargo-hongg installieren.

   ```bash
   cargo install cargo-hongg --locked
   ```

3. In den honggfuzz-Workspace wechseln.

   ```bash
   cd crates/bomscan-core/hfuzz
   ```

4. Ein Ziel fuzzen.

   ```bash
   cargo hongg run hfuzz_cyclonedx_json
   ```

### AFL++

1. cargo-afl installieren.

   ```bash
   cargo install cargo-afl --version 0.18.2 --locked
   ```

2. In den AFL++-Workspace wechseln.

   ```bash
   cd crates/bomscan-core/afl
   ```

3. AFL++ und die Ziele bauen. `--force` baut die LLVM-Laufzeit von AFL++ neu,
   wenn sie für ein anderes Rust-Nightly gebaut wurde; ohne diese Option bricht
   `cargo afl config` mit "AFL LLVM runtime was already built" ab.

   ```bash
   cargo afl config --build --force && cargo afl build
   ```

4. Ein Ziel aus dem gemeinsamen Seed-Korpus fuzzen.

   ```bash
   cargo afl fuzz -i ../fuzz/corpus/fuzz_spdx_json -o out target/debug/afl_spdx_json
   ```

### test-fuzz

Die test-fuzz-Wrapper sind `tf_cyclonedx_json`, `tf_cyclonedx_xml`,
`tf_spdx_json` und `tf_spdx_tag_value` in `parser::fuzz_drive`. Das installierte
`cargo-test-fuzz` muss dieselbe Version haben wie die Dev-Abhängigkeit
`test-fuzz` (8.1.1).

1. cargo-test-fuzz installieren.

   ```bash
   cargo install cargo-test-fuzz --version 8.1.1 --locked
   ```

2. Den Korpus aus den Seed-Dateien erfassen.

   ```bash
   cargo test -p bomscan-core --lib parser::tests::test_fuzz_wrappers
   ```

3. Einen Wrapper 60 Sekunden lang fuzzen. cargo-test-fuzz 8 nimmt das Ziel als
   letztes Argument, mit seinem vollständigen Pfad; eine Option `--target` gibt
   es nicht. `cargo test-fuzz -p bomscan-core --list` zeigt die Namen.
   `--exit-code` schaltet den AFL++-Bildschirm ab und beendet mit 0, wenn das
   Zeitlimit erreicht ist.

   ```bash
   cargo test-fuzz -p bomscan-core --exact --exit-code --max-total-time 60 parser::fuzz_drive::tf_spdx_json
   ```

## Formale und dynamische Prüfungen ausführen

### Kani-Beweise

Die Beweis-Harnesses liegen im Modul `proofs` von
`crates/bomscan-core/src/version.rs`. Sie werden nur unter `cfg(kani)`
kompiliert.

1. Kani in der festgelegten Version installieren.

   ```bash
   cargo install --locked kani-verifier --version 0.68.0
   ```

2. Kani einrichten.

   ```bash
   cargo kani setup
   ```

3. In das Core-Crate wechseln.

   ```bash
   cd crates/bomscan-core
   ```

4. Alle Beweise ausführen.

   ```bash
   cargo kani
   ```

### Miri

Miri führt die reinen Module `version`, `license` und `parser` aus. SQLite- und
Netzwerkcode kann unter Miri nicht laufen. Tests mit sehr großen Eingaben sind
mit `#[cfg_attr(miri, ignore)]` markiert.

1. Die Miri-Komponente für die Nightly-Toolchain installieren.

   ```bash
   rustup +nightly component add miri
   ```

2. Die Tests unter Miri ausführen.

   ```bash
   MIRIFLAGS=-Zmiri-disable-isolation PROPTEST_CASES=16 cargo +nightly miri test -p bomscan-core --lib -- version:: license:: parser:: --skip auto_generate --skip test_fuzz_wrappers
   ```

### cargo-mutants

Die Konfiguration steht in `.cargo/mutants.toml`. Sie nutzt das Cargo-Profil
`mutants` aus der Wurzel-`Cargo.toml` und führt die Tests mit cargo-nextest aus.
Tests, Benchmarks, Fuzz-Wrapper und die Kani-Beweise sind ausgenommen. Der
nächtliche Job schlägt fehl, wenn der Mutation-Score von `bomscan-core` unter 90
% liegt.

1. cargo-mutants und cargo-nextest installieren.

   ```bash
   cargo install cargo-mutants cargo-nextest --locked
   ```

2. Die Mutanten des Core-Crates ausführen.

   ```bash
   cargo mutants -p bomscan-core -j 4 --no-shuffle
   ```

Die Ergebnisse liegen in `mutants.out/`. Die Datei `mutants.out/outcomes.json`
enthält die Anzahl der gefangenen, verfehlten, abgelaufenen und nicht
lebensfähigen Mutanten.

Der nächtliche Job berechnet den Score als gefangen / (gefangen + verfehlt +
abgelaufen). Nicht lebensfähige Mutanten zählen nicht. Ein vollständiger Lauf
dauert auf dem CI-Runner etwa eine Stunde. Zum lokalen Prüfen einer Datei deren
Pfad angeben und cargo-mutants nur die Bibliothekstests ausführen lassen:

```bash
cargo mutants -p bomscan-core --file crates/bomscan-core/src/vuln/nvd.rs -j 2 -- --lib
```

`mutants.out/missed.txt` listet die Mutanten, die kein Test erkannt hat. Ein
Test fehlt, wenn ein verfehlter Mutant etwas ändert, das ein Nutzer beobachten
kann. Einige Mutanten können das Verhalten nicht ändern, zum Beispiel `|` zu `^`
auf Bits, die sich nie überlappen; diese bleiben stehen.

## Benchmarks ausführen

Die criterion-Benchmarks in `crates/bomscan-core/benches/sbom.rs` messen die
kritischen Pfade eines Scans mit 10, 100, 1 000 und 10 000 Komponenten. Sie
dienen dem Vergleich einer Änderung mit einer gespeicherten Baseline auf einem
ruhigen Rechner. Als Merge-Gate sind sie nicht geeignet.

1. Vor der Änderung eine Baseline speichern.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --save-baseline before
   ```

2. Die Änderung vornehmen.

3. Mit der Baseline vergleichen.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --baseline before
   ```

## End-to-End-Suites ausführen

### Bruno-API-Tests

Die Bruno-Sammlung in `test/bruno/collections/` prüft den HTTP-Vertrag von
`bomscan-server` in drei Ordnern: `auth`, `health` und `scans`. Das
Runner-Skript `test/bruno/run.sh` startet den Server nicht. Es benötigt `node`
und `npm` und führt die festgelegte Bruno-CLI (`@usebruno/cli@3.2.2`) über `npm`
aus. Alle Optionen stehen in der
[Referenz des Runners](../test/bruno/run.README.md).

Der Server legt `bomscan-server.db` in seinem Arbeitsverzeichnis an und lauscht
auf Port 3000. Ihn in einem temporären Verzeichnis starten, damit die
Testdatenbank den Klon nicht verunreinigt.

1. Den Server bauen.

   ```bash
   cargo build --locked -p bomscan-server
   ```

2. Den Pfad des Repositorys speichern.

   ```bash
   repo="$(pwd)"
   ```

3. In ein neues temporäres Verzeichnis wechseln.

   ```bash
   cd "$(mktemp -d)"
   ```

4. Den Server im Hintergrund starten.

   ```bash
   "${repo}/target/debug/bomscan-server" &
   ```

5. In das Repository zurückwechseln.

   ```bash
   cd "${repo}"
   ```

6. Prüfen, dass der Server antwortet. Die erwartete Ausgabe ist `ok`.

   ```bash
   curl --silent --fail http://127.0.0.1:3000/health
   ```

7. Die Sammlung mit der Umgebung `development` ausführen.

   ```bash
   bash test/bruno/run.sh development
   ```

8. Den Server stoppen.

   ```bash
   kill %1
   ```

Exit-Code 0 bedeutet, dass jeder Ordner bestanden und alle seine Anfragen
ausgeführt hat. Die JUnit- und JSON-Berichte liegen in `test/bruno/results/`,
sofern `BRUNO_RESULTS_DIR` kein anderes Verzeichnis festlegt.

### Playwright-Berichtstests

Die Playwright-Suite prüft den HTML-Bericht und den EU-CRA-Bericht in Chromium,
Firefox und WebKit: Darstellung, Skript-Injektion, keine externen Anfragen und
WCAG 2.2 AA mit axe-core. Das Runner-Skript `test/playwright/run.sh` baut eine
Fixture-Schwachstellendatenbank aus `test/fixtures/vuln-db.sql`, erzeugt vier
Berichte offline, stellt sie über HTTPS mit einem lokalen Entwicklungszertifikat
bereit und führt die Suite aus. Es benötigt `node`, `sqlite3`, `openssl` und
`curl`. Alle Optionen stehen in der
[Referenz des Runners](../test/playwright/run.README.md).

1. Die CLI bauen.

   ```bash
   cargo build --locked -p bomscan
   ```

2. In das Verzeichnis der Suite wechseln.

   ```bash
   cd test/playwright
   ```

3. Die festgelegten npm-Pakete installieren.

   ```bash
   npm ci
   ```

4. Die drei Browser installieren.

   ```bash
   npm run install:browser
   ```

5. Die Typprüfung der Suite ausführen.

   ```bash
   npm run typecheck
   ```

6. In das Wurzelverzeichnis des Repositorys zurückwechseln.

   ```bash
   cd ../..
   ```

7. Die Berichte erzeugen und die Suite ausführen.

   ```bash
   bash test/playwright/run.sh
   ```

Exit-Code 0 bedeutet, dass jeder Test bestanden hat. Den HTML-Bericht des
letzten Laufs zeigt `npm run report` in `test/playwright` an.

## Shell- und Härtungsprüfungen ausführen

### Shell-Skripte und bats-Geschwistertests

Jedes Bash-Skript hat eine Geschwisterdatei `.bats` mit Tests und eine
Geschwisterdatei `.README.md`. Die bats-Dateien benötigen bats 1.5.0 oder neuer.

1. Die Syntax der Skripte prüfen.

   ```bash
   bash -n scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

2. ShellCheck mit allen optionalen Prüfungen ausführen.

   ```bash
   shellcheck -o all scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

3. Die bats-Tests ausführen.

   ```bash
   bats scripts/verify_elf_hardening.bats test/bruno/run.bats test/playwright/run.bats
   ```

### ELF-Härtungsprüfung

`scripts/verify_elf_hardening.sh` liest Linux-ELF-Programme mit `readelf` und
prüft vier Eigenschaften: PIE, RELRO, Full RELRO und einen nicht ausführbaren
Stack. Das Skript benötigt GNU binutils und läuft unter Linux. Details stehen in
der [Referenz des Skripts](../scripts/verify_elf_hardening.README.md).

1. Die Release-Binärdateien für das Linux-Ziel bauen.

   ```bash
   cargo build --release --locked --target x86_64-unknown-linux-gnu -p bomscan -p bomscan-server
   ```

2. Beide Binärdateien prüfen.

   ```bash
   bash scripts/verify_elf_hardening.sh target/x86_64-unknown-linux-gnu/release/bomscan target/x86_64-unknown-linux-gnu/release/bomscan-server
   ```

Exit-Code 0 bedeutet, dass jede Binärdatei alle vier Prüfungen bestanden hat.
Exit-Code 1 bedeutet, dass mindestens eine Prüfung fehlgeschlagen ist. Der
Release-Workflow führt dieselbe Prüfung für jede Linux-Binärdatei vor dem
Paketieren aus.

## Sicherheitshinweise

Sicherheitshinweise sind CSAF-2.1-Dokumente in
`csaf/<year>/<number>/bomscan-sa-<year>-<number>.json`. Neben jedem Hinweis
liegen fünf Prüfsummendateien mit den Endungen `.sha-256`, `.sha-512`,
`.sha3-512`, `.shake256-512` und `.blake3-512`. Dieses Repository enthält kein
Skript, das Hinweise oder Prüfsummen erzeugt. Schwachstellen sind wie in der
[Sicherheitsrichtlinie](../SECURITY.md) beschrieben zu melden.

## Ablauf eines Beitrags

Maßgeblich ist der [Leitfaden für Beiträge](../CONTRIBUTING.md). Kurz gefasst:

1. Für eine nicht triviale Änderung zuerst ein Issue eröffnen.
2. Das Repository forken und einen Feature-Branch von `master` anlegen.
3. Tests für neues Verhalten schreiben. Für eine Fehlerbehebung einen
   Regressionstest hinzufügen.
4. `cargo fmt`, `cargo clippy -- -D warnings` und `cargo test` ausführen.
5. Einen Pull Request eröffnen, der erklärt, was sich geändert hat und warum.

Die CI (`.github/workflows/ci.yml`) führt bei jedem Pull Request die Jobs für
Formatierung, Clippy, Tests, ELF-Härtung, Shell, Bruno und Playwright aus. Ein
Pull Request muss alle bestehen. Das [Änderungsprotokoll](../CHANGELOG.md)
listet die Änderungen pro Release.

## Verwandte Dokumente

- [README des Repositorys](../README.md)
- [Leitfaden für Beiträge](../CONTRIBUTING.md)
- [Sicherheitsrichtlinie](../SECURITY.md)
- [Änderungsprotokoll](../CHANGELOG.md)
- [Beispiel-SBOMs](../examples/README.md)
- [arc42-Architekturdokumentation](arc42/en/)

## Referenzen

Spezifikationen:

- [SPDX-2.3-Spezifikation](https://spdx.github.io/spdx-spec/v2.3/)
- [Überblick über die CycloneDX-Spezifikation](https://cyclonedx.org/specification/overview/)
- [Dokumentation der OSV.dev-API](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [CISA-Katalog der Known Exploited Vulnerabilities](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/)
- [OASIS-Spezifikation CSAF 2.1](https://docs.oasis-open.org/csaf/csaf/v2.1/)
- [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/)
- [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Werkzeuge und Bibliotheken:

- [Das Cargo-Buch](https://doc.rust-lang.org/cargo/)
- [Dokumentation von rustfmt](https://rust-lang.github.io/rustfmt/)
- [Dokumentation von Clippy](https://doc.rust-lang.org/clippy/)
- [Git-Dokumentation (`core.hooksPath`)](https://git-scm.com/doc)
- [Rechtschreibprüfung typos](https://github.com/crate-ci/typos)
- [axum: das HTTP-Framework des Servers](https://docs.rs/axum/latest/axum/)
- [rustls: die TLS-Bibliothek der HTTP-Clients](https://docs.rs/rustls/latest/rustls/)
- [mimalloc: der Allokator und sein Secure Mode](https://github.com/microsoft/mimalloc)
- [Das proptest-Buch](https://proptest-rs.github.io/proptest/)
- [Rust Fuzz Book: cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)
- [honggfuzz](https://github.com/google/honggfuzz)
- [cargo-hongg (Crate `hongg`)](https://docs.rs/hongg)
- [Dokumentation von AFL++](https://aflplus.plus/docs/)
- [Rust Fuzz Book: afl.rs](https://rust-fuzz.github.io/book/afl.html)
- [test-fuzz](https://github.com/trailofbits/test-fuzz)
- [Dokumentation des Kani Rust Verifier](https://model-checking.github.io/kani/)
- [Miri](https://github.com/rust-lang/miri)
- [Dokumentation von cargo-mutants](https://mutants.rs/)
- [cargo-nextest](https://nexte.st/)
- [Benutzerhandbuch von Criterion.rs](https://bheisler.github.io/criterion.rs/book/)
- [Dokumentation der Bruno-CLI](https://docs.usebruno.com/bru-cli/overview)
- [Dokumentation von Playwright Test](https://playwright.dev/docs/intro)
- [axe-core für Playwright](https://playwright.dev/docs/accessibility-testing)
- [Dokumentation von bats-core](https://bats-core.readthedocs.io/)
- [ShellCheck](https://www.shellcheck.net/)
- [GNU binutils: `readelf`](https://sourceware.org/binutils/docs/binutils/readelf.html)
- [Handbuch von curl](https://curl.se/docs/manpage.html)

Verwandte Dokumente in diesem Repository:

- [Testsequenzen](Test_Sequences.de.md)
- [bomscan-Referenz: Befehle, Optionen und HTTP-API](../REFERENCE.md)
- [Benutzerhandbuch](User_Guide.de.md)
- [Administratorhandbuch](Administrator_Guide.de.md)
- [Leitfaden für Beiträge](../CONTRIBUTING.md)
- [arc42-Architekturdokumentation](arc42/en/)
