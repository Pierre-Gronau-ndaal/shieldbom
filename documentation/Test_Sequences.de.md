# bomscan-Testsequenzen

Dieses Dokument ist die manuell gepflegte maßgebliche Quelle für die
ausführbaren Testsequenzen des bomscan-Workspace. Jeder nummerierte Abschnitt
beschreibt eine Testebene. Er nennt den Zweck, die Voraussetzungen und die
Befehle. Er nennt außerdem das Bestehenskriterium, den CI-Job und den aktuellen
Bestand. Abschnitt §13 listet, was die ndaal Definition of Done verlangt und
diesem Repository noch fehlt.

Alle Befehle im Stammverzeichnis des Repositorys ausführen, sofern ein Schritt
nicht in ein anderes Verzeichnis wechselt. Dieses Dokument in derselben Änderung
aktualisieren, die einen Test, ein Fuzz-Ziel, einen Beweis oder eine Suite
hinzufügt, entfernt oder umbenennt.

## Überblick

Die Ebenen bilden eine Pyramide. Die schnellen Ebenen unten laufen bei jedem
Pull Request. Die langsamen und tiefen Ebenen oben laufen jede Nacht oder von
Hand.

| §   | Ebene                        | Werkzeug                  | Bestand                          | Läuft in CI                       |
| --- | ---------------------------- | ------------------------- | -------------------------------- | --------------------------------- |
| §1  | Unit und Integration         | `cargo test`              | 601 Tests                        | `ci.yml`, Job `test`              |
| §2  | Eigenschaftsbasiert          | proptest                  | 26 Eigenschaften in 3 Dateien    | `ci.yml`; `deep-testing.yml`-Lauf |
| §3  | Live-Known-Answer            | `cargo test -- --ignored` | 4 Tests                          | nein                              |
| §4  | Benchmarks                   | criterion                 | 3 Gruppen in 1 Datei             | nein                              |
| §5  | Fuzzing                      | 4 Engines                 | 4 Ziele pro Engine               | `deep-testing.yml`                |
| §6  | Model Checking               | Kani 0.68.0               | 4 Beweise                        | `deep-testing.yml`, Job `kani`    |
| §7  | Undefiniertes Verhalten      | Miri                      | 3 reine Module                   | `deep-testing.yml`, Job `miri`    |
| §8  | Mutationstests               | cargo-mutants             | `bomscan-core`, Untergrenze 90 % | `deep-testing.yml`, Job `mutants` |
| §9  | HTTP-API-Vertrag             | Bruno                     | 32 Anfragen, 100 Assertions      | `ci.yml`, Job `bruno`             |
| §10 | Berichtsdarstellung und a11y | Playwright mit axe-core   | 30 Tests in 3 Browsern           | `ci.yml`, Job `playwright`        |
| §11 | Shell-Skripte                | bash -n, ShellCheck, bats | 3 Skripte, 183 bats-Tests        | `ci.yml`, Job `shell`             |
| §12 | Binär-Härtung                | `verify_elf_hardening.sh` | 2 Ziele, 4 Prüfungen pro Binär   | `ci.yml`, Job `elf-hardening`     |

`ci.yml` läuft bei jedem Push auf `master` und bei jedem Pull Request.
`deep-testing.yml` läuft jede Nacht um 02:17 UTC und bei manuellem Start.

## §1 Unit- und Integrationstests

### Zweck

Die Unit-Tests prüfen die Funktionen der drei Crates. Sie decken das Parsen von
SBOMs, den Abgleich von Versionen und Bereichen sowie die Clients für OSV.dev,
NVD und CISA KEV ab. Sie decken außerdem die Lizenzprüfungen, die
Berichtsgeneratoren, die CLI und den HTTP-Server ab. Sie laufen offline.

### Voraussetzungen

- Die stabile Rust-Toolchain.

### Sequenz

1. Alle Tests aller Targets im Workspace ausführen.

   ```bash
   cargo test --workspace --all-targets
   ```

2. Die Dokumentationstests ausführen. Der Lauf mit `--all-targets` enthält sie
   nicht, deshalb ist dieser Lauf Pflicht.

   ```bash
   cargo test --workspace --doc
   ```

### Bestehenskriterium

Beide Befehle enden mit Exit-Code 0. Jede Zeile `test result:` zeigt `0 failed`.
Die Zahl der ignorierten Tests ist 6: die 4 Live-Tests aus §3 und die 2
Live-Selbstaktualisierungstests in `crates/bomscan-cli/tests/updater_live.rs`.

### CI

`ci.yml`, Job `test`, führt beide Befehle bei jedem Pull Request aus.

### Bestand

| Crate            | Ort                                                                                                               | Tests |
| ---------------- | ----------------------------------------------------------------------------------------------------------------- | ----- |
| `bomscan-core`   | Module in `src/`                                                                                                  | 445   |
| `bomscan-core`   | `tests/capfs_boundary.rs`, `tests/db_home.rs`, `tests/test_path_security.rs`                                      | 64    |
| `bomscan` (CLI)  | `src/` (Bibliothek und Binärprogramm)                                                                             | 45    |
| `bomscan` (CLI)  | `tests/capfs_cli.rs`, `offline_db_cli.rs`, `self_update_is_mandatory.rs`, `update_cli.rs`, `updater_transport.rs` | 39    |
| `bomscan-server` | `src/`                                                                                                            | 8     |

Die 445 Tests in den Modulen von `bomscan-core` enthalten 8 Tests, die das
Attribut `test_fuzz` für die 4 test-fuzz-Wrapper aus §5.4 erzeugt. Die
Client-Tests für OSV.dev, NVD und CISA KEV erhalten ihre Antworten von einem
lokalen HTTP-Server (`vuln::test_http`), daher laufen auch sie offline. Die 26
Proptest-Eigenschaften aus §2 und die ignorierten Live-Tests aus §3 stehen nicht
in dieser Tabelle.

Der Workspace hat noch keine Dokumentationstests. Der Lauf mit `--doc` läuft und
meldet 0 Tests. Den Lauf beibehalten, damit ein neues Dokumentationsbeispiel
getestet wird.

## §2 Eigenschaftsbasierte Tests

### Zweck

Die proptest-Suites kodieren Invarianten statt einzelner Beispiele. Sie erzeugen
Eingaben, prüfen jede Invariante und verkleinern einen Fehlschlag auf eine
minimale Eingabe. Die Parser-Suite treibt dieselben Rümpfe in
`parser::fuzz_drive` an wie die vier Fuzz-Engines aus §5. So deckt das schnelle
Gate `cargo test` auch den Fuzz-Vertrag ab.

### Voraussetzungen

- Die stabile Rust-Toolchain.

### Sequenz

1. Die drei Suites mit ihrer Standardzahl an Fällen ausführen.

   ```bash
   cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
   ```

2. Optional: den langen Lauf des nächtlichen Jobs ausführen.

   ```bash
   PROPTEST_CASES=4096 cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
   ```

### Bestehenskriterium

Der Befehl endet mit Exit-Code 0 und zeigt `0 failed` für jede Suite. Schlägt
eine Eigenschaft fehl, schreibt proptest die verkleinerte Eingabe in eine Datei
`*.proptest-regressions` neben der Suite. Diese Datei mit der Korrektur
committen. Die nächsten Läufe spielen die gespeicherte Eingabe zuerst ab.

### CI

- `ci.yml`, Job `test`, führt die Suites mit ihrer Standardzahl an Fällen aus.
- `deep-testing.yml`, Job `proptest-long`, führt sie mit `PROPTEST_CASES=4096`
  aus.

### Bestand

Alle Suites liegen in `crates/bomscan-core/tests/`.

| Datei                 | Eigenschaften | Standardfälle | Invarianten                                                                                                                                                                                                                    |
| --------------------- | ------------- | ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `proptest_version.rs` | 14            | 1 024         | das Parsen von Versionen gerät nie in Panik; die Anzeige ist umkehrbar; die Ordnung stimmt mit der Gleichheit überein, ist antisymmetrisch und transitiv; Bereichsgrenzen; Herstellerabgleich; CPE 2.2 und 2.3 stimmen überein |
| `proptest_license.rs` | 4             | 1 024         | jede Meldung ist erfasst; eine fehlende Lizenz wird einmal gemeldet; permissive und eigene Lizenzen lösen nichts aus; Copyleft wird in SPDX-Ausdrücken gefunden                                                                |
| `proptest_parser.rs`  | 8             | 512           | die vier Parser sind auf beliebigen Bytes total; Komponentennamen mit Path Traversal überstehen keinen der vier Parser                                                                                                         |

`proptest_version.proptest-regressions` enthält zwei gespeicherte Fehlerfälle.

## §3 Live-Known-Answer-Tests

### Zweck

Die Known-Answer-Tests scannen kleine SBOMs gegen die Live-Dienste OSV.dev, NVD
und CISA KEV. Sie prüfen, ob bestimmte CVEs gemeldet werden oder nicht. Sie
prüfen keine Gesamtzahlen, weil sich NVD täglich ändert. Diese Tests finden
Lücken, die Offline-Unit-Tests nicht finden, zum Beispiel ein Versionsformat,
das der Abgleich nicht vergleicht.

**NOTICE:** Diese Tests senden die Komponentennamen und -versionen der
Test-SBOMs an OSV.dev, NVD und CISA KEV. Eine Host-Richtlinie kann diesen
Verkehr verbieten. Die Tests nur auf einem Host ausführen, der diese Dienste
erreichen darf.

### Voraussetzungen

- Die stabile Rust-Toolchain.
- Netzwerkzugang zu OSV.dev, NVD und CISA KEV.
- Optional: ein NVD-API-Schlüssel in `BOMSCAN_NVD_API_KEY`. Ohne Schlüssel
  erlaubt NVD nur wenige Anfragen, und ein Scan kann an einem Ratenlimit
  scheitern.

### Sequenz

1. Optional: den eigenen NVD-API-Schlüssel setzen.

   ```bash
   export BOMSCAN_NVD_API_KEY='<your-nvd-api-key>'
   ```

2. Die ignorierten Tests nacheinander ausführen.

   ```bash
   cargo test -p bomscan --test known_answer_live -- --ignored --test-threads=1
   ```

### Bestehenskriterium

Der Befehl endet mit Exit-Code 0 und zeigt `4 passed`. Ein unvollständiger Scan
(Exit-Code 2 von `bomscan`) lässt den Test fehlschlagen. Meist ist das
Ratenlimit von NVD die Ursache: `BOMSCAN_NVD_API_KEY` setzen und die Tests
erneut ausführen.

### CI

Kein Workflow führt diese Tests aus. Sie sind standardmäßig `#[ignore]`.

### Bestand

`crates/bomscan-cli/tests/known_answer_live.rs` enthält 4 Tests. Die Fixtures
liegen in `crates/bomscan-cli/tests/fixtures/known-answer/`.

| Test                                   | Fixture                           |
| -------------------------------------- | --------------------------------- |
| `openssl_3_0_8_generic`                | `openssl-3.0.8-generic.cdx.json`  |
| `openssl_1_1_1k_conan`                 | `openssl-1.1.1k-conan.cdx.json`   |
| `openssl_1_0_1f_generic_heartbleed`    | `openssl-1.0.1f-generic.cdx.json` |
| `openssl_1_0_1g_generic_no_heartbleed` | `openssl-1.0.1g-generic.cdx.json` |

## §4 Benchmarks

### Zweck

Die criterion-Benchmarks messen die heißen Pfade eines Scans. Sie dienen dazu,
auf einer ruhigen Maschine gegen eine gespeicherte Baseline festzustellen, ob
eine Optimierung wirkt. Sie nicht als Merge-Gate verwenden: Ein geteilter
CI-Runner ist für Wanduhr-Vergleiche zu unruhig.

### Voraussetzungen

- Die stabile Rust-Toolchain.
- Eine ruhige Maschine. Während der Messung keine anderen schweren Jobs
  ausführen.

### Sequenz

1. Vor der Änderung eine Baseline speichern.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --save-baseline before
   ```

2. Die Änderung vornehmen.

3. Gegen die Baseline vergleichen.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --baseline before
   ```

### Bestehenskriterium

Es gibt kein automatisches Bestehenskriterium. Die Veränderung lesen, die
criterion für jeden Benchmark meldet. Eine Verschlechterung außerhalb der
Rauschschwelle braucht vor dem Merge eine Begründung.

### CI

Kein Workflow führt die Benchmarks aus.

### Bestand

`crates/bomscan-core/benches/sbom.rs` baut seine Eingaben aus den Beispiel-SBOMs
in `examples/`, mit 10, 100, 1 000 und 10 000 Komponenten.

| Gruppe          | Benchmarks                                                  |
| --------------- | ----------------------------------------------------------- |
| `parse_sbom`    | `cyclonedx_json` und `spdx_json`, je einer pro Eingabegröße |
| `version`       | `semver_parse`, `range_contains`                            |
| `license_check` | einer pro Eingabegröße                                      |

## §5 Fuzzing

### Zweck

Die vier SBOM-Parser lesen nicht vertrauenswürdige Eingaben. Vier Fuzz-Engines
suchen nach Eingaben, die einen Parser in Panik versetzen, hängen lassen oder
unsichere Ausgaben akzeptieren lassen. Jede Engine ruft dieselben Rümpfe in
`parser::fuzz_drive` auf. Jeder Rumpf ignoriert Bytes, die kein UTF-8 sind, und
parst den Text. Er löst absichtlich eine Panik aus, wenn ein geparstes SBOM eine
Invariante verletzt, zum Beispiel ein Komponentenname mit Path Traversal. So
meldet ein Fuzzer eine unsichere Ausgabe als Absturz.

### Bestand

| Engine          | Ort                          | Ziele                                                                                    |
| --------------- | ---------------------------- | ---------------------------------------------------------------------------------------- |
| cargo-fuzz      | `crates/bomscan-core/fuzz/`  | `fuzz_cyclonedx_json`, `fuzz_cyclonedx_xml`, `fuzz_spdx_json`, `fuzz_spdx_tag_value`     |
| honggfuzz       | `crates/bomscan-core/hfuzz/` | `hfuzz_cyclonedx_json`, `hfuzz_cyclonedx_xml`, `hfuzz_spdx_json`, `hfuzz_spdx_tag_value` |
| AFL++           | `crates/bomscan-core/afl/`   | `afl_cyclonedx_json`, `afl_cyclonedx_xml`, `afl_spdx_json`, `afl_spdx_tag_value`         |
| test-fuzz 8.1.1 | `parser::fuzz_drive`         | `tf_cyclonedx_json`, `tf_cyclonedx_xml`, `tf_spdx_json`, `tf_spdx_tag_value`             |

Der Seed-Korpus liegt in `crates/bomscan-core/fuzz/corpus/fuzz_<target>/`. Er
hat 10 Dateien: 6 für `cyclonedx_json`, 2 für `spdx_json` und je 1 für
`cyclonedx_xml` und `spdx_tag_value`. Die Workspaces für honggfuzz und AFL++
haben eigene `Cargo.toml` und `Cargo.lock`.

### Voraussetzungen

- Die Nightly-Rust-Toolchain.
- Für honggfuzz: die Systembibliotheken `binutils-dev` und `libunwind-dev`
  (Paketnamen für Debian und Ubuntu).

### Bestehenskriterium

Für jede Engine: Der Lauf endet am Zeitlimit und meldet keinen Absturz. Eine
Absturzeingabe ist ein Testfall. Sie dem Korpus oder einem Unit-Test hinzufügen,
dann den Parser korrigieren.

### CI

| Engine     | Workflow und Job                   | Was der Job tut                                   |
| ---------- | ---------------------------------- | ------------------------------------------------- |
| cargo-fuzz | `deep-testing.yml`, Job `fuzz`     | fuzzt jedes Ziel 15 Minuten lang                  |
| honggfuzz  | `deep-testing.yml`, `fuzz-engines` | baut die Ziele                                    |
| AFL++      | `deep-testing.yml`, `fuzz-engines` | baut die Ziele                                    |
| test-fuzz  | `deep-testing.yml`, `fuzz-engines` | erfasst den Korpus, fuzzt jeden Wrapper 60 s lang |

Der Job `fuzz` lädt bei einem Fehlschlag die Absturzeingaben als Artefakt
`fuzz-artifacts-<target>` hoch.

### §5.1 cargo-fuzz (libFuzzer)

1. cargo-fuzz installieren.

   ```bash
   cargo install cargo-fuzz --locked
   ```

2. In das Core-Crate wechseln.

   ```bash
   cd crates/bomscan-core
   ```

3. Ein Arbeitsverzeichnis für die neuen Korpuseinträge anlegen.

   ```bash
   mkdir -p /tmp/corpus
   ```

4. Ein Ziel 15 Minuten lang fuzzen, wie der nächtliche Job. Den Seed-Korpus als
   zweites Korpusverzeichnis verwenden.

   ```bash
   cargo +nightly fuzz run fuzz_cyclonedx_json /tmp/corpus fuzz/corpus/fuzz_cyclonedx_json -- -max_total_time=900
   ```

5. Die Schritte 3 und 4 für `cyclonedx_xml`, `spdx_json` und `spdx_tag_value`
   wiederholen.

cargo-fuzz schreibt eine Absturzeingabe nach
`crates/bomscan-core/fuzz/artifacts/`.

### §5.2 honggfuzz

1. Die Systembibliotheken installieren.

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

4. Die Ziele bauen. Diesen Schritt führt der nächtliche Job aus.

   ```bash
   cargo build
   ```

5. Ein Ziel fuzzen. Den Lauf mit Strg+C beenden.

   ```bash
   cargo hongg run hfuzz_cyclonedx_json
   ```

### §5.3 AFL++

1. cargo-afl installieren.

   ```bash
   cargo install cargo-afl --version 0.18.2 --locked
   ```

2. In den AFL++-Workspace wechseln.

   ```bash
   cd crates/bomscan-core/afl
   ```

3. AFL++ und die Ziele bauen. Diesen Schritt führt der nächtliche Job aus.

   ```bash
   cargo afl config --build --force && cargo afl build
   ```

4. Ein Ziel mit dem gemeinsamen Seed-Korpus fuzzen. Den Lauf mit Strg+C beenden.

   ```bash
   cargo afl fuzz -i ../fuzz/corpus/fuzz_spdx_json -o out target/debug/afl_spdx_json
   ```

AFL++ schreibt Absturzeingaben nach `out/default/crashes/`.

### §5.4 test-fuzz

Das installierte `cargo-test-fuzz` muss dieselbe Version haben wie die
Dev-Abhängigkeit `test-fuzz` (8.1.1).

1. cargo-test-fuzz installieren.

   ```bash
   cargo install cargo-test-fuzz --version 8.1.1 --locked
   ```

2. Den Korpus aus den Seed-Dateien erfassen. Der Unit-Test
   `parser::tests::test_fuzz_wrappers_take_the_seed_corpus` ruft jeden Wrapper
   mit dem Seed-Korpus auf.

   ```bash
   cargo test -p bomscan-core --lib parser::tests::test_fuzz_wrappers
   ```

3. Jeden Wrapper 60 Sekunden lang fuzzen, wie der nächtliche Job.

   ```bash
   for t in tf_cyclonedx_json tf_cyclonedx_xml tf_spdx_json tf_spdx_tag_value; do cargo test-fuzz -p bomscan-core --exact --exit-code --max-total-time 60 "parser::fuzz_drive::$t"; done
   ```

## §6 Model Checking mit Kani

### Zweck

Kani beweist Eigenschaften des Versionsvergleichs für alle Eingaben innerhalb
einer Schranke, nicht nur für Stichproben. Eine falsche Versionsordnung oder
Bereichsprüfung lässt den Scanner eine CVE für eine korrigierte Version melden
oder eine verwundbare Version übersehen.

### Voraussetzungen

- Kani 0.68.0. Genau diese festgelegte Version verwenden.
- Die Beweise kompilieren nur unter `cfg(kani)`. `cargo test` führt sie nicht
  aus.

### Sequenz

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

### Bestehenskriterium

Der Befehl endet mit Exit-Code 0. Kani meldet `VERIFICATION:- SUCCESSFUL` für
jeden Harness und endet mit dieser Zusammenfassung:

```text
Complete - 4 successfully verified harnesses, 0 failures, 4 total.
```

### CI

`deep-testing.yml`, Job `kani`, führt jede Nacht dieselbe Sequenz aus.

### Bestand

Die 4 Beweis-Harnesses liegen im Modul `proofs` von
`crates/bomscan-core/src/version.rs`.

| Beweis                              | Eigenschaft und Schranke                                                        |
| ----------------------------------- | ------------------------------------------------------------------------------- |
| `order_agrees_with_eq`              | `Ord` stimmt mit `Eq` überein und ist antisymmetrisch; vier Segmente in 0..=255 |
| `half_open_range_agrees_with_order` | `[lo, hi)` enthält `v` genau dann, wenn `lo <= v < hi`; Segmente in 0..=255     |
| `unparsed_range_matches_nothing`    | ein Bereich mit nicht geparster Grenze trifft nichts; jede Bereichsform         |
| `numeric_part_is_total`             | `parse_numeric_part` gerät nie in Panik; jede Eingabe von genau 3 Bytes         |

## §7 Undefiniertes Verhalten mit Miri

### Zweck

Miri führt die Tests in einem Interpreter aus, der undefiniertes Verhalten
erkennt, zum Beispiel einen Zugriff außerhalb der Grenzen oder einen ungültigen
Zeiger. Miri führt die reinen Module `version`, `license` und `parser` von
`bomscan-core` aus. SQLite (C-Code) und Netzwerkcode können nicht unter Miri
laufen.

### Voraussetzungen

- Die Nightly-Rust-Toolchain mit der Komponente `miri`.

### Sequenz

1. Die Miri-Komponente installieren.

   ```bash
   rustup +nightly component add miri
   ```

2. Die Tests der reinen Module unter Miri ausführen. Der Befehl überspringt die
   test-fuzz-Tests, weil sie Prozesse starten.

   ```bash
   MIRIFLAGS=-Zmiri-disable-isolation PROPTEST_CASES=16 cargo +nightly miri test -p bomscan-core --lib -- version:: license:: parser:: --skip auto_generate --skip test_fuzz_wrappers
   ```

### Bestehenskriterium

Der Befehl endet mit Exit-Code 0. Miri meldet kein undefiniertes Verhalten.

### CI

`deep-testing.yml`, Job `miri`, führt jede Nacht denselben Befehl aus.

### Bestand

Zwei Tests lesen sehr große Eingaben und sind im Interpreter zu langsam. Sie
tragen das Attribut `#[cfg_attr(miri, ignore)]`, daher überspringt Miri sie:

- `parser::tests::file_size_limit_is_inclusive`
- `parser::tests::component_limit_is_inclusive`

`cargo test` (§1) führt beide Tests aus.

## §8 Mutationstests mit cargo-mutants

### Zweck

cargo-mutants ändert den Quellcode in kleinen Schritten, zum Beispiel ersetzt es
`==` durch `!=`, und führt für jede Änderung (einen Mutanten) die Tests aus. Ein
Mutant, den kein Test erkennt, zeigt eine Testlücke. Zeilenabdeckung kann diese
Lücke nicht zeigen.

### Voraussetzungen

- Die stabile Rust-Toolchain.
- cargo-mutants und cargo-nextest. `.cargo/mutants.toml` setzt
  `test_tool = "nextest"`.
- Das Cargo-Profil `mutants` in der Wurzel-`Cargo.toml`. Es erbt von `test` und
  schaltet die Debug-Informationen ab.
- Einige Stunden Rechenzeit. Der nächtliche Job hat ein Limit von 360 Minuten.

### Sequenz

1. cargo-mutants und cargo-nextest installieren.

   ```bash
   cargo install cargo-mutants cargo-nextest --locked
   ```

2. Die Mutanten des Core-Crates ausführen.

   ```bash
   cargo mutants -p bomscan-core -j 4 --no-shuffle
   ```

3. Den Mutation Score aus `mutants.out/outcomes.json` berechnen.

   ```bash
   jq '100 * .caught / (.caught + .missed + .timeout)' mutants.out/outcomes.json
   ```

4. `mutants.out/missed.txt` lesen. Für jeden übersehenen Mutanten einen Test
   schreiben, der an diesem Mutanten fehlschlägt.

### Bestehenskriterium

Der Mutation Score `caught / (caught + missed + timeout)` beträgt 90 % oder
mehr. Nicht lebensfähige Mutanten (Mutanten, die nicht kompilieren) zählen nicht
zum Score.

### CI

`deep-testing.yml`, Job `mutants`, führt Schritt 2 jede Nacht aus, berechnet den
Score und schlägt unter 90 % fehl. Der Job lädt `mutants.out/` als Artefakt
`mutants-out` hoch.

### Bestand

`.cargo/mutants.toml` nimmt diese Pfade und Funktionen von der Mutation aus:

- Build-Skripte, Tests, Benchmarks und Beispiele;
- die Fuzz-Workspaces `fuzz/`, `hfuzz/` und `afl/`;
- Implementierungen von `Debug` und `Display`;
- die Kani-Beweise (`proofs::`), weil nur `cargo kani` sie ausführt;
- die Fuzz-Rümpfe (`fuzz_drive::`), weil ihre einzige Prüfung „keine Panik“
  lautet.

Der nächtliche Lauf vom 19.12.2026 auf Commit `7fd92fb` hat für das gesamte
`bomscan-core` 76 % gemessen: 787 Mutanten, 538 erkannt, 167 übersehen, 3
Zeitüberschreitungen und 79 nicht lebensfähig. Das liegt unter der Untergrenze,
daher ist der Job fehlgeschlagen. Die meisten übersehenen Mutanten lagen in den
Clients für OSV.dev, NVD und CISA KEV, in den Berichtsschreibern und in den
Datenbankfunktionen, die auf `$HOME` beruhen; die nach diesem Lauf hinzugefügten
Tests zielen auf sie. Ein früherer Teillauf hat 99 % allein für `version.rs`,
`parser/mod.rs` und `license/mod.rs` gemessen (109 Mutanten, 98 erkannt, 0
übersehen, 1 Zeitüberschreitung, 10 nicht lebensfähig).

Der Lauf auf Commit `224ccfa` mit diesen Tests ergab 96,9 %: 858 Mutanten, 742
erkannt, 18 nicht erkannt, 6 Timeouts und 92 nicht kompilierbar. 13 der 18 nicht
erkannten Mutanten liegen in Funktionen, die nur die echte Adresse von OSV.dev,
NVD oder CISA KEV oder die echte Standardausgabe an eine getestete Funktion
weitergeben (`query_batch`, `fetch_kev_lookup`, `match_vulnerabilities`,
`render`). 2 können das Verhalten nicht ändern. Tests für die übrigen 3 kamen
nach diesem Lauf hinzu.

## §9 HTTP-API-Vertrag mit Bruno

### Zweck

Die Bruno-Collection prüft den HTTP-Vertrag von `bomscan-server`: Statuscodes,
Fehlerrümpfe, Authentifizierung, Kontentrennung, Paging, Größenlimits und
unbekannte Routen. Alle Optionen von `test/bruno/run.sh` stehen in
[der Runner-Referenz](../test/bruno/run.README.md).

### Voraussetzungen

- Die stabile Rust-Toolchain.
- `node`, `npm` und `curl`. Der Runner führt die festgelegte Bruno-CLI
  (`@usebruno/cli@3.2.2`) über `npm` aus.
- Port 3000 auf `127.0.0.1` ist frei.

Der Runner startet den Server nicht. Der Server legt `bomscan-server.db` in
seinem Arbeitsverzeichnis an. Ihn in einem temporären Verzeichnis starten, damit
die Testdatenbank den eigenen Klon nicht verschmutzt.

### Sequenz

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

5. Zurück in das Repository wechseln.

   ```bash
   cd "${repo}"
   ```

6. Prüfen, ob der Server antwortet. Die erwartete Ausgabe ist `ok`.

   ```bash
   curl --silent --fail http://127.0.0.1:3000/health
   ```

7. Die Collection mit der Umgebung `development` ausführen.

   ```bash
   bash test/bruno/run.sh development
   ```

8. Den Server stoppen.

   ```bash
   kill %1
   ```

### Bestehenskriterium

`run.sh` endet mit Exit-Code 0. Jeder Ordner muss bestehen, und die Zahl der
Anfragen, die die Bruno-CLI ausgeführt hat, muss der Zahl der `.bru`-Dateien im
Ordner entsprechen. Ein abgeschnittener Lauf schlägt fehl. Die JUnit- und
JSON-Berichte liegen in `test/bruno/results/`, sofern `BRUNO_RESULTS_DIR` kein
anderes Verzeichnis setzt.

### CI

`ci.yml`, Job `bruno`, baut den Server, startet ihn, wartet auf `/health`, führt
`bash test/bruno/run.sh --no-emoji development` aus und stoppt den Server. Der
Job lädt die Berichte als Artefakt `bruno-results` hoch.

### Bestand

Die Collection liegt in `test/bruno/collections/`. Die Umgebung ist
`test/bruno/environments/development.bru`.

| Ordner   | Anfragen | Test-Assertions | Umfang                                                                         |
| -------- | -------- | --------------- | ------------------------------------------------------------------------------ |
| `auth`   | 8        | 27              | Registrierung, doppelte und ungültige Eingaben, falsche Methode, Größenlimit   |
| `health` | 3        | 9               | Health-Check, falsche Methode, unbekannte Route                                |
| `scans`  | 21       | 64              | Anmeldedaten, Anlegen, Abrufen, Auflisten, Paging, Kontentrennung, Größenlimit |
| Summe    | 32       | 100             |                                                                                |

## §10 Berichtsdarstellung und Barrierefreiheit mit Playwright

### Zweck

bomscan hat keine Weboberfläche. Seine Browser-Ausgabe sind der HTML-Scanbericht
und der EU-CRA-Bericht. Die Playwright-Suite prüft beide Berichte in Chromium,
Firefox und WebKit: den Inhalt, Script-Injection, keine externen Anfragen und
WCAG 2.2 AA mit axe-core. Alle Optionen von `test/playwright/run.sh` stehen in
[der Runner-Referenz](../test/playwright/run.README.md).

### Voraussetzungen

- Die stabile Rust-Toolchain.
- `node`, `npm`, `sqlite3`, `openssl` und `curl`.
- Port 8443 ist frei. `PLAYWRIGHT_PORT` setzt einen anderen Port.

Der Runner baut eine Fixture-Schwachstellendatenbank aus
`test/fixtures/vuln-db.sql` in einem temporären `HOME`. Er erzeugt vier Berichte
offline, liefert sie mit einem lokalen Entwicklungszertifikat über HTTPS aus,
führt die Suite aus und stoppt den Server.

### Sequenz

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

5. Die Typen der Suite prüfen.

   ```bash
   npm run typecheck
   ```

6. Zurück in das Stammverzeichnis des Repositorys wechseln.

   ```bash
   cd ../..
   ```

7. Die Berichte erzeugen und die Suite ausführen.

   ```bash
   bash test/playwright/run.sh
   ```

### Bestehenskriterium

`run.sh` endet mit Exit-Code 0, und Playwright meldet `30 passed`. Der
HTML-Bericht des letzten Laufs öffnet sich mit `npm run report` in
`test/playwright`.

### CI

`ci.yml`, Job `playwright`, installiert die Browser mit ihren
Systemabhängigkeiten, prüft die Typen der Suite und führt
`bash test/playwright/run.sh --no-emoji` aus. Der Job lädt `playwright-report/`
und `test-results/` als Artefakt `playwright-report` hoch.

### Bestand

`test/playwright/tests/reports.spec.ts` enthält 10 Tests. Jeder Test läuft in 3
Browser-Projekten (`chromium`, `firefox`, `webkit`), daher hat ein Lauf 30
Tests. Die Versionen sind festgelegt: `@playwright/test` 1.65.2 und
`@axe-core/playwright` 4.14.1.

| Gruppe                                   | Tests | Prüfung                                                         |
| ---------------------------------------- | ----- | --------------------------------------------------------------- |
| HTML-Scanbericht                         | 1     | Zusammenfassung, Komponenten, Schwachstellen und Lizenzprobleme |
| EU-CRA-Bericht                           | 1     | Produktidentifikation und Checkliste                            |
| Script-Injection                         | 4     | Payloads in SBOM, Datenbank und Metadaten erscheinen als Text   |
| eigenständige Berichte                   | 2     | ein Bericht lädt nichts außer sich selbst                       |
| Barrierefreiheit (WCAG 2.2 AA, axe-core) | 2     | keine Verstöße gegen WCAG 2.2 AA                                |

## §11 Shell-Skripte und bats-Schwestertests

### Zweck

Jedes Bash-Skript im Repository hat eine benachbarte `.bats`-Testdatei und eine
benachbarte `.README.md`. Die Prüfungen finden Syntaxfehler, ShellCheck-Befunde
und Änderungen am Kommandozeilenvertrag der Skripte.

### Voraussetzungen

- Bash, ShellCheck und bats 1.5.0 oder neuer.
- Optional: shfmt. Ohne shfmt werden die shfmt-Tests übersprungen.

### Sequenz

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

### Bestehenskriterium

Alle drei Befehle enden mit Exit-Code 0. bats gibt `1..183` aus und keine Zeile,
die mit `not ok` beginnt. Ein Test, der ein optionales Werkzeug nicht findet,
gibt `# skip` aus und schlägt nicht fehl.

### CI

`ci.yml`, Job `shell`, führt die drei Befehle aus.

### Bestand

| Skript                            | bats-Datei                          | Tests |
| --------------------------------- | ----------------------------------- | ----- |
| `scripts/verify_elf_hardening.sh` | `scripts/verify_elf_hardening.bats` | 63    |
| `test/bruno/run.sh`               | `test/bruno/run.bats`               | 59    |
| `test/playwright/run.sh`          | `test/playwright/run.bats`          | 61    |
| Summe                             |                                     | 183   |

## §12 ELF-Härtungsprüfung

### Zweck

`scripts/verify_elf_hardening.sh` liest Linux-ELF-Programme mit `readelf` und
prüft vier Eigenschaften: PIE, RELRO, Full RELRO und einen nicht ausführbaren
Stack (NX). Die Build-Flags sind Konfiguration. Das Binär ist der Beleg. Eine
fehlende Datei, ein symbolischer Link oder eine Datei, die `readelf` nicht lesen
kann, ist ein Fehlschlag. Details stehen in
[der Skript-Referenz](../scripts/verify_elf_hardening.README.md).

### Voraussetzungen

- Linux mit GNU binutils (`readelf`).
- Die stabile Rust-Toolchain mit dem Target `x86_64-unknown-linux-gnu`.

### Sequenz

1. Die Release-Binärdateien für das Linux-Target bauen.

   ```bash
   cargo build --release --locked --target x86_64-unknown-linux-gnu -p bomscan -p bomscan-server
   ```

2. Beide Binärdateien prüfen.

   ```bash
   bash scripts/verify_elf_hardening.sh target/x86_64-unknown-linux-gnu/release/bomscan target/x86_64-unknown-linux-gnu/release/bomscan-server
   ```

### Bestehenskriterium

Exit-Code 0: Jedes Binär hat alle vier Prüfungen bestanden. Exit-Code 1:
Mindestens eine Prüfung ist fehlgeschlagen.

### CI

`ci.yml`, Job `elf-hardening`, baut und prüft die Release-Binärdateien für zwei
Targets: `bomscan` und `bomscan-server` für `x86_64-unknown-linux-gnu` sowie
`bomscan` für `aarch64-unknown-linux-musl` (gebaut mit `cross`). Der
Release-Workflow führt dieselbe Prüfung für jedes Linux-Binär aus, bevor er es
paketiert.

## §13 Lücken gegenüber der Definition of Done

Die ndaal Definition of Done für Rust-Code verlangt mehr Testebenen, als dieses
Repository hat. Dieser Abschnitt hält die Lücken fest. Er ist keine Anleitung:
Keine dieser Sequenzen existiert bisher im Repository.

| Anforderung der Definition of Done                                                                                            | Stand in diesem Repository                                                                                                                                                                                             |
| ----------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| sqlmap-Lauf für jeden Endpunkt mit dynamischen Eingaben                                                                       | Keine sqlmap-Sequenz. `GET /api/v1/scans` nimmt `limit` und `offset` an, und die JSON-Rümpfe von `POST /api/v1/auth/register` und `POST /api/v1/scans` sind dynamische Eingaben. Der Server speichert Daten in SQLite. |
| Zeilenabdeckung von 85 % oder mehr (`cargo tarpaulin --fail-under 85`)                                                        | Keine Abdeckungsmessung und kein Abdeckungs-Gate.                                                                                                                                                                      |
| Mutation Score von 90 % oder mehr für jedes Crate                                                                             | Das nächtliche Gate deckt nur `bomscan-core` ab. `bomscan` (CLI) und `bomscan-server` werden nicht mutiert.                                                                                                            |
| TLS-Test mit testssl.sh                                                                                                       | Kein TLS-Test. `bomscan-server` liefert reines HTTP auf Port 3000 aus und hat keinen TLS-Listener.                                                                                                                     |
| Lasttest (goose oder oha)                                                                                                     | Kein Lasttest.                                                                                                                                                                                                         |
| DAST-Scan (OWASP ZAP oder ein anderer Scanner)                                                                                | Kein DAST-Scan.                                                                                                                                                                                                        |
| Bruno-Basisfälle für bedingte Anfragen und HATEOAS-`_links`                                                                   | Noch nicht anwendbar: Die API sendet weder `ETag` noch `_links`. Die Bruno-Suite deckt die übrigen Basisfälle ab.                                                                                                      |
| Gate-Runner-Skripte in `tests/scripts/` (zum Beispiel `test_proptest.sh`, `test_fuzzing_targets.sh`, `test_cargo_mutants.sh`) | Nicht vorhanden. Die CI-Workflows rufen die Werkzeuge direkt auf.                                                                                                                                                      |
| Fuzz-Läufe mit jeder Engine (skills/rust-fuzzing)                                                                             | Nur cargo-fuzz fuzzt in CI. Die Jobs für honggfuzz und AFL++ bauen die Ziele, fuzzen aber nicht.                                                                                                                       |

## Referenzen

Spezifikationen und Dienste:

- [SPDX-2.3-Spezifikation](https://spdx.github.io/spdx-spec/v2.3/)
- [Überblick über die CycloneDX-Spezifikation](https://cyclonedx.org/specification/overview/)
- [Dokumentation der OSV.dev-API](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [NVD-API-Schlüssel anfordern](https://nvd.nist.gov/developers/request-an-api-key)
- [CISA-Katalog der Known Exploited Vulnerabilities](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: Namensspezifikation CPE 2.3](https://csrc.nist.gov/pubs/ir/7695/final)
- [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Werkzeuge:

- [Das Cargo-Buch: `cargo test` und `cargo bench`](https://doc.rust-lang.org/cargo/)
- [Das rustdoc-Buch: Dokumentationstests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
- [Das proptest-Buch](https://proptest-rs.github.io/proptest/)
- [Rust Fuzz Book: cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)
- [Optionen von libFuzzer](https://llvm.org/docs/LibFuzzer.html)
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
- [Handbuch von jq](https://jqlang.org/manual/)
- [SQLite: der Befehl `sqlite3`](https://sqlite.org/cli.html)
- [Handbuch von curl](https://curl.se/docs/manpage.html)

Verwandte Dokumente in diesem Repository:

- [Entwicklerhandbuch](Developer_Guide.de.md)
- [bomscan-Referenz: Befehle, Optionen und HTTP-API](../REFERENCE.md)
- [Leitfaden für Beiträge](../CONTRIBUTING.md)
- [Referenz des Bruno-Runners](../test/bruno/run.README.md)
- [Referenz des Playwright-Runners](../test/playwright/run.README.md)
- [Referenz des ELF-Härtungsskripts](../scripts/verify_elf_hardening.README.md)
- [arc42-Architekturdokumentation](arc42/en/)
