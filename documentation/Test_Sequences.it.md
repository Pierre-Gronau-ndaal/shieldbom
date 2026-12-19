# Sequenze di test di bomscan

Questo documento è la fonte di riferimento, curata a mano, delle sequenze di
test eseguibili del workspace di bomscan. Ogni sezione numerata descrive un
livello di test. Indica lo scopo, i prerequisiti e i comandi. Indica anche il
criterio di superamento, il job di CI e l'inventario attuale. La sezione §13
elenca ciò che la Definition of done di ndaal richiede e che manca ancora a
questo repository.

Eseguire tutti i comandi dalla radice del repository, salvo quando un passo
indica un'altra directory. Aggiornare questo documento nella stessa modifica che
aggiunge, rimuove o rinomina un test, un target di fuzzing, una dimostrazione o
una suite.

## Panoramica

I livelli formano una piramide. I livelli veloci alla base girano a ogni pull
request. I livelli lenti e profondi in cima girano ogni notte o a mano.

| §   | Livello                         | Strumento                 | Inventario                        | Esecuzione in CI                        |
| --- | ------------------------------- | ------------------------- | --------------------------------- | --------------------------------------- |
| §1  | Unitari e di integrazione       | `cargo test`              | 601 test                          | `ci.yml`, job `test`                    |
| §2  | Basati su proprietà             | proptest                  | 26 proprietà in 3 file            | `ci.yml`; passata di `deep-testing.yml` |
| §3  | Known-answer dal vivo           | `cargo test -- --ignored` | 4 test                            | no                                      |
| §4  | Benchmark                       | criterion                 | 3 gruppi in 1 file                | no                                      |
| §5  | Fuzzing                         | 4 motori                  | 4 target per motore               | `deep-testing.yml`                      |
| §6  | Model checking                  | Kani 0.68.0               | 4 dimostrazioni                   | `deep-testing.yml`, job `kani`          |
| §7  | Comportamento indefinito        | Miri                      | 3 moduli puri                     | `deep-testing.yml`, job `miri`          |
| §8  | Test di mutazione               | cargo-mutants             | `bomscan-core`, soglia 90 %       | `deep-testing.yml`, job `mutants`       |
| §9  | Contratto dell'API HTTP         | Bruno                     | 32 richieste, 100 asserzioni      | `ci.yml`, job `bruno`                   |
| §10 | Resa dei report e accessibilità | Playwright con axe-core   | 30 test in 3 browser              | `ci.yml`, job `playwright`              |
| §11 | Script shell                    | bash -n, ShellCheck, bats | 3 script, 183 test bats           | `ci.yml`, job `shell`                   |
| §12 | Hardening dei binari            | `verify_elf_hardening.sh` | 2 target, 4 controlli per binario | `ci.yml`, job `elf-hardening`           |

`ci.yml` gira a ogni push su `master` e a ogni pull request. `deep-testing.yml`
gira ogni notte alle 02:17 UTC e su avvio manuale.

## §1 Test unitari e di integrazione

### Scopo

I test unitari controllano le funzioni dei tre crate. Coprono l'analisi degli
SBOM, il confronto di versioni e intervalli e i client di OSV.dev, NVD e CISA
KEV. Coprono anche i controlli delle licenze, i generatori di report, la CLI e
il server HTTP. Girano offline.

### Prerequisiti

- La toolchain Rust stabile.

### Sequenza

1. Eseguire tutti i test di tutti i target del workspace.

   ```bash
   cargo test --workspace --all-targets
   ```

2. Eseguire i test della documentazione. La passata `--all-targets` non li
   include, quindi questa passata è obbligatoria.

   ```bash
   cargo test --workspace --doc
   ```

### Criterio di superamento

Entrambi i comandi terminano con il codice 0. Ogni riga `test result:` mostra
`0 failed`. Il numero di test ignorati è 6: i 4 test dal vivo della §3 e i 2
test dal vivo dell'aggiornamento automatico in
`crates/bomscan-cli/tests/updater_live.rs`.

### CI

`ci.yml`, job `test`, esegue entrambi i comandi a ogni pull request.

### Inventario

| Crate            | Posizione                                                                                                         | Test |
| ---------------- | ----------------------------------------------------------------------------------------------------------------- | ---- |
| `bomscan-core`   | moduli di `src/`                                                                                                  | 445  |
| `bomscan-core`   | `tests/capfs_boundary.rs`, `tests/db_home.rs`, `tests/test_path_security.rs`                                      | 64   |
| `bomscan` (CLI)  | `src/` (libreria e binario)                                                                                       | 45   |
| `bomscan` (CLI)  | `tests/capfs_cli.rs`, `offline_db_cli.rs`, `self_update_is_mandatory.rs`, `update_cli.rs`, `updater_transport.rs` | 39   |
| `bomscan-server` | `src/`                                                                                                            | 8    |

I 445 test nei moduli di `bomscan-core` comprendono 8 test che l'attributo
`test_fuzz` genera per i 4 wrapper test-fuzz della §5.4. I test dei client
OSV.dev, NVD e CISA KEV ricevono le risposte da un server HTTP locale
(`vuln::test_http`), quindi anche loro vengono eseguiti offline. Le 26 proprietà
proptest della §2 e i test dal vivo ignorati della §3 non sono in questa
tabella.

Il workspace non ha ancora test della documentazione. La passata `--doc` gira e
riporta 0 test. Mantenere la passata, così che un nuovo esempio di
documentazione venga testato.

## §2 Test basati su proprietà

### Scopo

Le suite proptest codificano invarianti, non singoli esempi. Generano input,
controllano ogni invariante e riducono un fallimento a un input minimo. La suite
dei parser chiama gli stessi corpi `parser::fuzz_drive` dei quattro motori di
fuzzing della §5. Così il gate veloce `cargo test` copre anche il contratto di
fuzzing.

### Prerequisiti

- La toolchain Rust stabile.

### Sequenza

1. Eseguire le tre suite con il numero di casi predefinito.

   ```bash
   cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
   ```

2. Facoltativo: eseguire la passata lunga del job notturno.

   ```bash
   PROPTEST_CASES=4096 cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
   ```

### Criterio di superamento

Il comando termina con il codice 0 e mostra `0 failed` per ogni suite. Quando
una proprietà fallisce, proptest scrive l'input ridotto in un file
`*.proptest-regressions` accanto alla suite. Fare il commit di questo file
insieme alla correzione. Le esecuzioni successive riproducono per primo l'input
salvato.

### CI

- `ci.yml`, job `test`, esegue le suite con il numero di casi predefinito.
- `deep-testing.yml`, job `proptest-long`, le esegue con `PROPTEST_CASES=4096`.

### Inventario

Tutte le suite si trovano in `crates/bomscan-core/tests/`.

| File                  | Proprietà | Casi predefiniti | Invarianti                                                                                                                                                                                                                                 |
| --------------------- | --------- | ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `proptest_version.rs` | 14        | 1.024            | l'analisi delle versioni non va mai in panic; la rappresentazione fa andata e ritorno; l'ordine concorda con l'uguaglianza, è antisimmetrico e transitivo; limiti degli intervalli; corrispondenza dei fornitori; CPE 2.2 e 2.3 concordano |
| `proptest_license.rs` | 4         | 1.024            | ogni problema è contabilizzato; una licenza mancante viene segnalata una volta; le licenze permissive e personalizzate non generano nulla; il copyleft viene trovato nelle espressioni SPDX                                                |
| `proptest_parser.rs`  | 8         | 512              | i quattro parser sono totali su byte arbitrari; i nomi di componenti con path traversal non superano nessuno dei quattro parser                                                                                                            |

`proptest_version.proptest-regressions` contiene due casi di fallimento salvati.

## §3 Test known-answer dal vivo

### Scopo

I test known-answer analizzano piccoli SBOM con i servizi dal vivo OSV.dev, NVD
e CISA KEV. Controllano che determinate CVE vengano segnalate o non vengano
segnalate. Non controllano i totali, perché NVD cambia ogni giorno. Questi test
trovano lacune che i test unitari offline non trovano, per esempio un formato di
versione che il confronto non gestisce.

**NOTICE:** Questi test inviano i nomi e le versioni dei componenti degli SBOM
di test a OSV.dev, NVD e CISA KEV. Una policy dell'host può vietare questo
traffico. Eseguire i test solo su un host autorizzato a raggiungere questi
servizi.

### Prerequisiti

- La toolchain Rust stabile.
- Accesso di rete a OSV.dev, NVD e CISA KEV.
- Facoltativo: una chiave API di NVD in `BOMSCAN_NVD_API_KEY`. Senza chiave, NVD
  consente poche richieste e una scansione può fermarsi su un limite di
  frequenza.

### Sequenza

1. Facoltativo: impostare la propria chiave API di NVD.

   ```bash
   export BOMSCAN_NVD_API_KEY='<your-nvd-api-key>'
   ```

2. Eseguire i test ignorati uno alla volta.

   ```bash
   cargo test -p bomscan --test known_answer_live -- --ignored --test-threads=1
   ```

### Criterio di superamento

Il comando termina con il codice 0 e mostra `4 passed`. Una scansione incompleta
(codice di uscita 2 di `bomscan`) fa fallire il test. Nella maggior parte dei
casi la causa è il limite di frequenza di NVD: impostare `BOMSCAN_NVD_API_KEY`
ed eseguire di nuovo i test.

### CI

Nessun workflow esegue questi test. Sono `#[ignore]` per impostazione
predefinita.

### Inventario

`crates/bomscan-cli/tests/known_answer_live.rs` contiene 4 test. Le fixture si
trovano in `crates/bomscan-cli/tests/fixtures/known-answer/`.

| Test                                   | Fixture                           |
| -------------------------------------- | --------------------------------- |
| `openssl_3_0_8_generic`                | `openssl-3.0.8-generic.cdx.json`  |
| `openssl_1_1_1k_conan`                 | `openssl-1.1.1k-conan.cdx.json`   |
| `openssl_1_0_1f_generic_heartbleed`    | `openssl-1.0.1f-generic.cdx.json` |
| `openssl_1_0_1g_generic_no_heartbleed` | `openssl-1.0.1g-generic.cdx.json` |

## §4 Benchmark

### Scopo

I benchmark criterion misurano i percorsi critici di una scansione. Servono a
capire se un'ottimizzazione funziona, su una macchina tranquilla, rispetto a una
baseline salvata. Non usarli come gate di merge: un runner di CI condiviso è
troppo rumoroso per confronti di tempo reale.

### Prerequisiti

- La toolchain Rust stabile.
- Una macchina tranquilla. Non eseguire altri job pesanti durante la misura.

### Sequenza

1. Salvare una baseline prima della modifica.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --save-baseline before
   ```

2. Apportare la modifica.

3. Confrontare con la baseline.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --baseline before
   ```

### Criterio di superamento

Non esiste un criterio di superamento automatico. Leggere la variazione che
criterion riporta per ogni benchmark. Una regressione oltre la soglia di rumore
richiede una motivazione prima del merge.

### CI

Nessun workflow esegue i benchmark.

### Inventario

`crates/bomscan-core/benches/sbom.rs` costruisce i propri input dagli SBOM di
esempio in `examples/`, con 10, 100, 1.000 e 10.000 componenti.

| Gruppo          | Benchmark                                                   |
| --------------- | ----------------------------------------------------------- |
| `parse_sbom`    | `cyclonedx_json` e `spdx_json`, uno per dimensione di input |
| `version`       | `semver_parse`, `range_contains`                            |
| `license_check` | uno per dimensione di input                                 |

## §5 Fuzzing

### Scopo

I quattro parser di SBOM leggono input non attendibili. Quattro motori di
fuzzing cercano input che mandino un parser in panic, lo blocchino o gli
facciano accettare un output non sicuro. Ogni motore chiama gli stessi corpi in
`parser::fuzz_drive`. Ogni corpo ignora i byte che non sono UTF-8 e analizza il
testo. Va in panic di proposito quando uno SBOM analizzato viola un invariante,
per esempio un nome di componente con path traversal. Così un fuzzer segnala un
output non sicuro come un crash.

### Inventario

| Motore          | Posizione                    | Target                                                                                   |
| --------------- | ---------------------------- | ---------------------------------------------------------------------------------------- |
| cargo-fuzz      | `crates/bomscan-core/fuzz/`  | `fuzz_cyclonedx_json`, `fuzz_cyclonedx_xml`, `fuzz_spdx_json`, `fuzz_spdx_tag_value`     |
| honggfuzz       | `crates/bomscan-core/hfuzz/` | `hfuzz_cyclonedx_json`, `hfuzz_cyclonedx_xml`, `hfuzz_spdx_json`, `hfuzz_spdx_tag_value` |
| AFL++           | `crates/bomscan-core/afl/`   | `afl_cyclonedx_json`, `afl_cyclonedx_xml`, `afl_spdx_json`, `afl_spdx_tag_value`         |
| test-fuzz 8.1.1 | `parser::fuzz_drive`         | `tf_cyclonedx_json`, `tf_cyclonedx_xml`, `tf_spdx_json`, `tf_spdx_tag_value`             |

Il corpus iniziale si trova in `crates/bomscan-core/fuzz/corpus/fuzz_<target>/`.
Contiene 10 file: 6 per `cyclonedx_json`, 2 per `spdx_json` e 1 ciascuno per
`cyclonedx_xml` e `spdx_tag_value`. I workspace di honggfuzz e AFL++ hanno i
propri `Cargo.toml` e `Cargo.lock`.

### Prerequisiti

- La toolchain Rust nightly.
- Per honggfuzz: le librerie di sistema `binutils-dev` e `libunwind-dev` (nomi
  dei pacchetti Debian e Ubuntu).

### Criterio di superamento

Per ogni motore: l'esecuzione si ferma al limite di tempo e non segnala alcun
crash. Un input che causa un crash è un caso di test. Aggiungerlo al corpus o a
un test unitario, poi correggere il parser.

### CI

| Motore     | Workflow e job                     | Che cosa fa il job                                            |
| ---------- | ---------------------------------- | ------------------------------------------------------------- |
| cargo-fuzz | `deep-testing.yml`, job `fuzz`     | esegue il fuzzing di ogni target per 15 minuti                |
| honggfuzz  | `deep-testing.yml`, `fuzz-engines` | compila i target                                              |
| AFL++      | `deep-testing.yml`, `fuzz-engines` | compila i target                                              |
| test-fuzz  | `deep-testing.yml`, `fuzz-engines` | cattura il corpus, esegue il fuzzing di ogni wrapper per 60 s |

In caso di fallimento, il job `fuzz` carica gli input che causano crash come
artefatto `fuzz-artifacts-<target>`.

### §5.1 cargo-fuzz (libFuzzer)

1. Installare cargo-fuzz.

   ```bash
   cargo install cargo-fuzz --locked
   ```

2. Spostarsi nel crate principale.

   ```bash
   cd crates/bomscan-core
   ```

3. Creare una directory di lavoro per le nuove voci del corpus.

   ```bash
   mkdir -p /tmp/corpus
   ```

4. Eseguire il fuzzing di un target per 15 minuti, come il job notturno. Usare
   il corpus iniziale come seconda directory di corpus.

   ```bash
   cargo +nightly fuzz run fuzz_cyclonedx_json /tmp/corpus fuzz/corpus/fuzz_cyclonedx_json -- -max_total_time=900
   ```

5. Ripetere i passi 3 e 4 per `cyclonedx_xml`, `spdx_json` e `spdx_tag_value`.

cargo-fuzz scrive un input che causa un crash in
`crates/bomscan-core/fuzz/artifacts/`.

### §5.2 honggfuzz

1. Installare le librerie di sistema.

   ```bash
   sudo apt-get install -y binutils-dev libunwind-dev
   ```

2. Installare cargo-hongg.

   ```bash
   cargo install cargo-hongg --locked
   ```

3. Spostarsi nel workspace di honggfuzz.

   ```bash
   cd crates/bomscan-core/hfuzz
   ```

4. Compilare i target. Questo è il passo che esegue il job notturno.

   ```bash
   cargo build
   ```

5. Eseguire il fuzzing di un target. Fermare l'esecuzione con Ctrl+C.

   ```bash
   cargo hongg run hfuzz_cyclonedx_json
   ```

### §5.3 AFL++

1. Installare cargo-afl.

   ```bash
   cargo install cargo-afl --version 0.18.2 --locked
   ```

2. Spostarsi nel workspace di AFL++.

   ```bash
   cd crates/bomscan-core/afl
   ```

3. Compilare AFL++ e i target. Questo è il passo che esegue il job notturno.

   ```bash
   cargo afl config --build --force && cargo afl build
   ```

4. Eseguire il fuzzing di un target dal corpus iniziale condiviso. Fermare
   l'esecuzione con Ctrl+C.

   ```bash
   cargo afl fuzz -i ../fuzz/corpus/fuzz_spdx_json -o out target/debug/afl_spdx_json
   ```

AFL++ scrive gli input che causano crash in `out/default/crashes/`.

### §5.4 test-fuzz

Il `cargo-test-fuzz` installato deve avere la stessa versione della dipendenza
di sviluppo `test-fuzz` (8.1.1).

1. Installare cargo-test-fuzz.

   ```bash
   cargo install cargo-test-fuzz --version 8.1.1 --locked
   ```

2. Catturare il corpus dai file iniziali. Il test unitario
   `parser::tests::test_fuzz_wrappers_take_the_seed_corpus` chiama ogni wrapper
   con il corpus iniziale.

   ```bash
   cargo test -p bomscan-core --lib parser::tests::test_fuzz_wrappers
   ```

3. Eseguire il fuzzing di ogni wrapper per 60 secondi, come il job notturno.

   ```bash
   for t in tf_cyclonedx_json tf_cyclonedx_xml tf_spdx_json tf_spdx_tag_value; do cargo test-fuzz -p bomscan-core --exact --exit-code --max-total-time 60 "parser::fuzz_drive::$t"; done
   ```

## §6 Model checking con Kani

### Scopo

Kani dimostra proprietà del confronto tra versioni per tutti gli input entro un
limite, non solo per dei campioni. Un ordine di versioni o un controllo di
intervallo errato fa segnalare allo scanner una CVE per una versione corretta o
gli fa perdere una versione vulnerabile.

### Prerequisiti

- Kani 0.68.0. Usare questa versione fissata.
- Le dimostrazioni compilano solo con `cfg(kani)`. `cargo test` non le esegue.

### Sequenza

1. Installare Kani nella versione fissata.

   ```bash
   cargo install --locked kani-verifier --version 0.68.0
   ```

2. Configurare Kani.

   ```bash
   cargo kani setup
   ```

3. Spostarsi nel crate principale.

   ```bash
   cd crates/bomscan-core
   ```

4. Eseguire tutte le dimostrazioni.

   ```bash
   cargo kani
   ```

### Criterio di superamento

Il comando termina con il codice 0. Kani riporta `VERIFICATION:- SUCCESSFUL` per
ogni harness e termina con questa riga di riepilogo:

```text
Complete - 4 successfully verified harnesses, 0 failures, 4 total.
```

### CI

`deep-testing.yml`, job `kani`, esegue la stessa sequenza ogni notte.

### Inventario

I 4 harness di dimostrazione si trovano nel modulo `proofs` di
`crates/bomscan-core/src/version.rs`.

| Dimostrazione                       | Proprietà e limite                                                                                |
| ----------------------------------- | ------------------------------------------------------------------------------------------------- |
| `order_agrees_with_eq`              | `Ord` concorda con `Eq` ed è antisimmetrico; quattro segmenti in 0..=255                          |
| `half_open_range_agrees_with_order` | `[lo, hi)` contiene `v` esattamente quando `lo <= v < hi`; segmenti in 0..=255                    |
| `unparsed_range_matches_nothing`    | un intervallo con un limite non analizzato non corrisponde a nulla; qualsiasi forma di intervallo |
| `numeric_part_is_total`             | `parse_numeric_part` non va mai in panic; ogni input di esattamente 3 byte                        |

## §7 Comportamento indefinito con Miri

### Scopo

Miri esegue i test in un interprete che rileva il comportamento indefinito, per
esempio un accesso fuori dai limiti o un puntatore non valido. Esegue i moduli
puri `version`, `license` e `parser` di `bomscan-core`. SQLite (codice C) e il
codice di rete non possono girare sotto Miri.

### Prerequisiti

- La toolchain Rust nightly con il componente `miri`.

### Sequenza

1. Installare il componente Miri.

   ```bash
   rustup +nightly component add miri
   ```

2. Eseguire i test dei moduli puri sotto Miri. Il comando salta i test di
   test-fuzz, perché avviano processi.

   ```bash
   MIRIFLAGS=-Zmiri-disable-isolation PROPTEST_CASES=16 cargo +nightly miri test -p bomscan-core --lib -- version:: license:: parser:: --skip auto_generate --skip test_fuzz_wrappers
   ```

### Criterio di superamento

Il comando termina con il codice 0. Miri non segnala alcun comportamento
indefinito.

### CI

`deep-testing.yml`, job `miri`, esegue lo stesso comando ogni notte.

### Inventario

Due test leggono input molto grandi e sono troppo lenti nell'interprete. Hanno
l'attributo `#[cfg_attr(miri, ignore)]`, quindi Miri li salta:

- `parser::tests::file_size_limit_is_inclusive`
- `parser::tests::component_limit_is_inclusive`

`cargo test` (§1) esegue entrambi i test.

## §8 Test di mutazione con cargo-mutants

### Scopo

cargo-mutants modifica il codice sorgente a piccoli passi, per esempio
sostituisce `==` con `!=`, ed esegue i test per ogni modifica (un mutante). Un
mutante che nessun test rileva rivela una lacuna nei test. La copertura delle
righe non può rivelare questa lacuna.

### Prerequisiti

- La toolchain Rust stabile.
- cargo-mutants e cargo-nextest. `.cargo/mutants.toml` imposta
  `test_tool = "nextest"`.
- Il profilo Cargo `mutants` nel `Cargo.toml` radice. Eredita da `test` e
  disattiva le informazioni di debug.
- Alcune ore di tempo macchina. Il job notturno ha un limite di 360 minuti.

### Sequenza

1. Installare cargo-mutants e cargo-nextest.

   ```bash
   cargo install cargo-mutants cargo-nextest --locked
   ```

2. Eseguire i mutanti del crate principale.

   ```bash
   cargo mutants -p bomscan-core -j 4 --no-shuffle
   ```

3. Calcolare il punteggio di mutazione da `mutants.out/outcomes.json`.

   ```bash
   jq '100 * .caught / (.caught + .missed + .timeout)' mutants.out/outcomes.json
   ```

4. Leggere `mutants.out/missed.txt`. Per ogni mutante non rilevato, scrivere un
   test che fallisca con quel mutante.

### Criterio di superamento

Il punteggio di mutazione `caught / (caught + missed + timeout)` è pari al 90 %
o superiore. I mutanti non validi (mutanti che non compilano) non contano nel
punteggio.

### CI

`deep-testing.yml`, job `mutants`, esegue il passo 2 ogni notte, calcola il
punteggio e fallisce sotto il 90 %. Il job carica `mutants.out/` come artefatto
`mutants-out`.

### Inventario

`.cargo/mutants.toml` esclude dalla mutazione questi percorsi e queste funzioni:

- gli script di build, i test, i benchmark e gli esempi;
- i workspace di fuzzing `fuzz/`, `hfuzz/` e `afl/`;
- le implementazioni di `Debug` e `Display`;
- le dimostrazioni Kani (`proofs::`), perché solo `cargo kani` le esegue;
- i corpi di fuzzing (`fuzz_drive::`), perché il loro unico controllo è «nessun
  panic».

L'esecuzione notturna del 19/12/2026 sul commit `7fd92fb` ha misurato il 76 %
sull'intero `bomscan-core`: 787 mutanti, 538 rilevati, 167 non rilevati, 3 in
timeout e 79 non validi. Il valore è inferiore alla soglia, quindi il job è
fallito. La maggior parte dei mutanti non rilevati si trovava nei client
OSV.dev, NVD e CISA KEV, nei generatori di report e nelle funzioni del database
basate su `$HOME`; i test aggiunti dopo quell'esecuzione li prendono di mira.
Un'esecuzione parziale precedente aveva misurato il 99 % solo su `version.rs`,
`parser/mod.rs` e `license/mod.rs` (109 mutanti, 98 rilevati, 0 non rilevati, 1
in timeout, 10 non validi).

L'esecuzione sul commit `224ccfa`, con quei test, ha misurato 96,9 %: 858
mutanti, 742 rilevati, 18 non rilevati, 6 timeout e 92 non validi. 13 dei 18 non
rilevati sono in funzioni che passano soltanto l'indirizzo reale di OSV.dev, NVD
o CISA KEV, o lo standard output reale, a una funzione testata (`query_batch`,
`fetch_kev_lookup`, `match_vulnerabilities`, `render`). 2 non possono cambiare
il comportamento. I test per gli altri 3 sono stati aggiunti dopo
quell'esecuzione.

## §9 Contratto dell'API HTTP con Bruno

### Scopo

La collection Bruno controlla il contratto HTTP di `bomscan-server`: codici di
stato, corpi di errore, autenticazione, isolamento degli account, paginazione,
limiti di dimensione e route sconosciute. Tutte le opzioni di
`test/bruno/run.sh` sono descritte nel
[riferimento del runner](../test/bruno/run.README.md).

### Prerequisiti

- La toolchain Rust stabile.
- `node`, `npm` e `curl`. Il runner avvia la CLI di Bruno fissata
  (`@usebruno/cli@3.2.2`) tramite `npm`.
- La porta 3000 su `127.0.0.1` è libera.

Il runner non avvia il server. Il server crea `bomscan-server.db` nella propria
directory di lavoro. Avviarlo in una directory temporanea, così che il database
di test non sporchi il clone.

### Sequenza

1. Compilare il server.

   ```bash
   cargo build --locked -p bomscan-server
   ```

2. Salvare il percorso del repository.

   ```bash
   repo="$(pwd)"
   ```

3. Spostarsi in una nuova directory temporanea.

   ```bash
   cd "$(mktemp -d)"
   ```

4. Avviare il server in background.

   ```bash
   "${repo}/target/debug/bomscan-server" &
   ```

5. Tornare nel repository.

   ```bash
   cd "${repo}"
   ```

6. Verificare che il server risponda. L'output atteso è `ok`.

   ```bash
   curl --silent --fail http://127.0.0.1:3000/health
   ```

7. Eseguire la collection con l'ambiente `development`.

   ```bash
   bash test/bruno/run.sh development
   ```

8. Fermare il server.

   ```bash
   kill %1
   ```

### Criterio di superamento

`run.sh` termina con il codice 0. Ogni cartella deve superare il test, e il
numero di richieste eseguite dalla CLI di Bruno deve essere uguale al numero di
file `.bru` nella cartella. Un'esecuzione troncata fallisce. I report JUnit e
JSON si trovano in `test/bruno/results/`, salvo quando `BRUNO_RESULTS_DIR`
imposta un'altra directory.

### CI

`ci.yml`, job `bruno`, compila il server, lo avvia, attende `/health`, esegue
`bash test/bruno/run.sh --no-emoji development` e ferma il server. Il job carica
i report come artefatto `bruno-results`.

### Inventario

La collection si trova in `test/bruno/collections/`. L'ambiente è
`test/bruno/environments/development.bru`.

| Cartella | Richieste | Asserzioni di test | Ambito                                                                                 |
| -------- | --------- | ------------------ | -------------------------------------------------------------------------------------- |
| `auth`   | 8         | 27                 | registrazione, input duplicato e non valido, metodo errato, limite di dimensione       |
| `health` | 3         | 9                  | controllo di salute, metodo errato, route sconosciuta                                  |
| `scans`  | 21        | 64                 | credenziali, creazione, lettura, elenco, paginazione, isolamento, limite di dimensione |
| Totale   | 32        | 100                |                                                                                        |

## §10 Resa dei report e accessibilità con Playwright

### Scopo

bomscan non ha un'interfaccia web. Il suo output per il browser è il report di
scansione HTML e il report CRA dell'UE. La suite Playwright controlla entrambi i
report in Chromium, Firefox e WebKit: il contenuto, l'iniezione di script,
l'assenza di richieste esterne e WCAG 2.2 AA con axe-core. Tutte le opzioni di
`test/playwright/run.sh` sono descritte nel
[riferimento del runner](../test/playwright/run.README.md).

### Prerequisiti

- La toolchain Rust stabile.
- `node`, `npm`, `sqlite3`, `openssl` e `curl`.
- La porta 8443 è libera. `PLAYWRIGHT_PORT` imposta un'altra porta.

Il runner costruisce un database di vulnerabilità di test da
`test/fixtures/vuln-db.sql` in una `HOME` temporanea. Genera quattro report
offline, li serve via HTTPS con un certificato di sviluppo locale, esegue la
suite e ferma il server.

### Sequenza

1. Compilare la CLI.

   ```bash
   cargo build --locked -p bomscan
   ```

2. Spostarsi nella directory della suite.

   ```bash
   cd test/playwright
   ```

3. Installare i pacchetti npm fissati.

   ```bash
   npm ci
   ```

4. Installare i tre browser.

   ```bash
   npm run install:browser
   ```

5. Controllare i tipi della suite.

   ```bash
   npm run typecheck
   ```

6. Tornare alla radice del repository.

   ```bash
   cd ../..
   ```

7. Generare i report ed eseguire la suite.

   ```bash
   bash test/playwright/run.sh
   ```

### Criterio di superamento

`run.sh` termina con il codice 0 e Playwright riporta `30 passed`. Per vedere il
report HTML dell'ultima esecuzione, eseguire `npm run report` in
`test/playwright`.

### CI

`ci.yml`, job `playwright`, installa i browser con le loro dipendenze di
sistema, controlla i tipi della suite ed esegue
`bash test/playwright/run.sh --no-emoji`. Il job carica `playwright-report/` e
`test-results/` come artefatto `playwright-report`.

### Inventario

`test/playwright/tests/reports.spec.ts` contiene 10 test. Ogni test gira in 3
progetti browser (`chromium`, `firefox`, `webkit`), quindi un'esecuzione conta
30 test. Le versioni sono fissate: `@playwright/test` 1.65.2 e
`@axe-core/playwright` 4.14.1.

| Gruppo                                | Test | Controllo                                                  |
| ------------------------------------- | ---- | ---------------------------------------------------------- |
| report di scansione HTML              | 1    | riepilogo, componenti, vulnerabilità e problemi di licenza |
| report CRA dell'UE                    | 1    | identificazione del prodotto e checklist                   |
| iniezione di script                   | 4    | i payload in SBOM, database e metadati appaiono come testo |
| report autonomi                       | 2    | un report non carica nulla oltre a sé stesso               |
| accessibilità (WCAG 2.2 AA, axe-core) | 2    | nessuna violazione di WCAG 2.2 AA                          |

## §11 Script shell e test bats gemelli

### Scopo

Ogni script Bash del repository ha un file di test `.bats` affiancato e un
`.README.md` affiancato. I controlli trovano errori di sintassi, segnalazioni di
ShellCheck e modifiche al contratto da riga di comando degli script.

### Prerequisiti

- Bash, ShellCheck e bats 1.5.0 o successivo.
- Facoltativo: shfmt. Senza shfmt, i test di shfmt vengono saltati.

### Sequenza

1. Controllare la sintassi degli script.

   ```bash
   bash -n scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

2. Eseguire ShellCheck con tutti i controlli facoltativi.

   ```bash
   shellcheck -o all scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

3. Eseguire i test bats.

   ```bash
   bats scripts/verify_elf_hardening.bats test/bruno/run.bats test/playwright/run.bats
   ```

### Criterio di superamento

I tre comandi terminano con il codice 0. bats stampa `1..183` e nessuna riga che
inizi con `not ok`. Un test che non trova uno strumento facoltativo stampa
`# skip` e non fallisce.

### CI

`ci.yml`, job `shell`, esegue i tre comandi.

### Inventario

| Script                            | File bats                           | Test |
| --------------------------------- | ----------------------------------- | ---- |
| `scripts/verify_elf_hardening.sh` | `scripts/verify_elf_hardening.bats` | 63   |
| `test/bruno/run.sh`               | `test/bruno/run.bats`               | 59   |
| `test/playwright/run.sh`          | `test/playwright/run.bats`          | 61   |
| Totale                            |                                     | 183  |

## §12 Controllo dell'hardening ELF

### Scopo

`scripts/verify_elf_hardening.sh` legge eseguibili ELF Linux con `readelf` e
controlla quattro proprietà: PIE, RELRO, Full RELRO e uno stack non eseguibile
(NX). I flag di compilazione sono configurazione. Il binario è la prova. Un file
mancante, un collegamento simbolico o un file che `readelf` non riesce a leggere
è un fallimento. I dettagli sono descritti nel
[riferimento dello script](../scripts/verify_elf_hardening.README.md).

### Prerequisiti

- Linux con GNU binutils (`readelf`).
- La toolchain Rust stabile con il target `x86_64-unknown-linux-gnu`.

### Sequenza

1. Compilare i binari di release per il target Linux.

   ```bash
   cargo build --release --locked --target x86_64-unknown-linux-gnu -p bomscan -p bomscan-server
   ```

2. Controllare entrambi i binari.

   ```bash
   bash scripts/verify_elf_hardening.sh target/x86_64-unknown-linux-gnu/release/bomscan target/x86_64-unknown-linux-gnu/release/bomscan-server
   ```

### Criterio di superamento

Codice di uscita 0: ogni binario ha superato tutti e quattro i controlli. Codice
di uscita 1: almeno un controllo è fallito.

### CI

`ci.yml`, job `elf-hardening`, compila e controlla i binari di release per due
target: `bomscan` e `bomscan-server` per `x86_64-unknown-linux-gnu`, e `bomscan`
per `aarch64-unknown-linux-musl` (compilato con `cross`). Il workflow di release
esegue lo stesso controllo su ogni binario Linux prima di impacchettarlo.

## §13 Lacune rispetto alla Definition of done

La Definition of done di ndaal per il codice Rust richiede più livelli di test
di quanti ne abbia questo repository. Questa sezione registra le lacune. Non è
una procedura: nessuna di queste sequenze esiste ancora nel repository.

| Requisito della Definition of done                                                                                              | Stato in questo repository                                                                                                                                                                            |
| ------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Passata sqlmap per ogni endpoint che riceve input dinamici                                                                      | Nessuna sequenza sqlmap. `GET /api/v1/scans` accetta `limit` e `offset`, e i corpi JSON di `POST /api/v1/auth/register` e `POST /api/v1/scans` sono input dinamici. Il server salva i dati in SQLite. |
| Copertura delle righe dell'85 % o superiore (`cargo tarpaulin --fail-under 85`)                                                 | Nessuna misura di copertura e nessun gate di copertura.                                                                                                                                               |
| Punteggio di mutazione del 90 % o superiore su ogni crate                                                                       | Il gate notturno copre solo `bomscan-core`. `bomscan` (CLI) e `bomscan-server` non vengono mutati.                                                                                                    |
| Test TLS con testssl.sh                                                                                                         | Nessun test TLS. `bomscan-server` serve HTTP in chiaro sulla porta 3000 e non ha un listener TLS.                                                                                                     |
| Test di carico (goose o oha)                                                                                                    | Nessun test di carico.                                                                                                                                                                                |
| Scansione DAST (OWASP ZAP o un altro scanner)                                                                                   | Nessuna scansione DAST.                                                                                                                                                                               |
| Casi base Bruno per richieste condizionali e `_links` HATEOAS                                                                   | Non ancora applicabile: l'API non invia né `ETag` né `_links`. La suite Bruno copre gli altri casi base.                                                                                              |
| Script runner dei gate in `tests/scripts/` (per esempio `test_proptest.sh`, `test_fuzzing_targets.sh`, `test_cargo_mutants.sh`) | Assenti. I workflow di CI chiamano direttamente gli strumenti.                                                                                                                                        |
| Esecuzioni di fuzzing con ogni motore (skills/rust-fuzzing)                                                                     | Solo cargo-fuzz esegue il fuzzing in CI. I job di honggfuzz e AFL++ compilano i target ma non eseguono il fuzzing.                                                                                    |

## Riferimenti

Specifiche e servizi:

- [Specifica SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/)
- [Panoramica della specifica CycloneDX](https://cyclonedx.org/specification/overview/)
- [Documentazione dell'API di OSV.dev](https://google.github.io/osv.dev/api/)
- [API NVD Vulnerability 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Richiesta di una chiave API di NVD](https://nvd.nist.gov/developers/request-an-api-key)
- [Catalogo CISA delle Known Exploited Vulnerabilities](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: specifica dei nomi CPE 2.3](https://csrc.nist.gov/pubs/ir/7695/final)
- [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Strumenti:

- [Il libro di Cargo: `cargo test` e `cargo bench`](https://doc.rust-lang.org/cargo/)
- [Il libro di rustdoc: test della documentazione](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
- [Il libro di proptest](https://proptest-rs.github.io/proptest/)
- [Rust Fuzz Book: cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)
- [Opzioni di libFuzzer](https://llvm.org/docs/LibFuzzer.html)
- [honggfuzz](https://github.com/google/honggfuzz)
- [cargo-hongg (crate `hongg`)](https://docs.rs/hongg)
- [Documentazione di AFL++](https://aflplus.plus/docs/)
- [Rust Fuzz Book: afl.rs](https://rust-fuzz.github.io/book/afl.html)
- [test-fuzz](https://github.com/trailofbits/test-fuzz)
- [Documentazione di Kani Rust Verifier](https://model-checking.github.io/kani/)
- [Miri](https://github.com/rust-lang/miri)
- [Documentazione di cargo-mutants](https://mutants.rs/)
- [cargo-nextest](https://nexte.st/)
- [Guida utente di Criterion.rs](https://bheisler.github.io/criterion.rs/book/)
- [Documentazione della CLI di Bruno](https://docs.usebruno.com/bru-cli/overview)
- [Documentazione di Playwright Test](https://playwright.dev/docs/intro)
- [axe-core per Playwright](https://playwright.dev/docs/accessibility-testing)
- [Documentazione di bats-core](https://bats-core.readthedocs.io/)
- [ShellCheck](https://www.shellcheck.net/)
- [GNU binutils: `readelf`](https://sourceware.org/binutils/docs/binutils/readelf.html)
- [Manuale di jq](https://jqlang.org/manual/)
- [SQLite: il comando `sqlite3`](https://sqlite.org/cli.html)
- [Manuale di curl](https://curl.se/docs/manpage.html)

Documenti correlati in questo repository:

- [Guida per lo sviluppatore](Developer_Guide.it.md)
- [Riferimento di bomscan: comandi, opzioni e API HTTP](../REFERENCE.md)
- [Guida ai contributi](../CONTRIBUTING.md)
- [Riferimento del runner Bruno](../test/bruno/run.README.md)
- [Riferimento del runner Playwright](../test/playwright/run.README.md)
- [Riferimento dello script di hardening ELF](../scripts/verify_elf_hardening.README.md)
- [Documentazione di architettura arc42](arc42/en/)
