# Guida per sviluppatori di bomscan

Questa guida è rivolta a chi modifica il codice sorgente di bomscan. Descrive
l'organizzazione del workspace, le convenzioni di codice, i principi di
progettazione e ogni livello di test di questo repository, con i comandi esatti
per eseguirli.

## Panoramica dell'architettura

bomscan è un workspace Rust con tre crate membri. Il file `Cargo.toml` nella
radice fissa la versione comune (0.3.9), l'edizione (2021), la licenza e tutte
le versioni delle dipendenze in `[workspace.dependencies]`. I crate membri le
ereditano con `workspace = true`.

| Crate            | Percorso                | Tipo     | Responsabilità                                                                                                                                                    |
| ---------------- | ----------------------- | -------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `bomscan-core`   | `crates/bomscan-core`   | libreria | Parser SBOM (SPDX JSON e tag-value, CycloneDX JSON e XML), ricerca delle vulnerabilità (OSV.dev, NVD, CISA KEV), controllo delle licenze, report, database locale |
| `bomscan`        | `crates/bomscan-cli`    | binario  | La riga di comando `bomscan`: `scan`, `validate`, `db`, `init` e `version`                                                                                        |
| `bomscan-server` | `crates/bomscan-server` | binario  | L'API HTTP axum che salva i report di scansione per account in SQLite; non pubblicata su crates.io                                                                |

### Confini tra i crate

- `bomscan-core` contiene tutta la logica di dominio. I suoi moduli sono
  `parser`, `vuln` (`osv`, `nvd`, `kev`), `license`, `version`, `report`
  (tabella, JSON, SARIF, HTML, report EU CRA e badge), `db`, `models`, `errors`
  e `http`.
- `bomscan-core` ha una sola feature opzionale, `cli` (attiva per impostazione
  predefinita). Deriva soltanto `clap::ValueEnum` per il formato di output dei
  report. I crate di fuzzing usano la libreria con `default-features = false`.
- `bomscan` (la CLI) elabora gli argomenti in `src/cli.rs`, genera la struttura
  del progetto in `src/init.rs` e chiama `bomscan-core` da `src/main.rs`. Non
  contiene logica di parsing né di ricerca.
- `bomscan-server` usa di `bomscan-core` solo il tipo `models::AnalysisReport`.
  Le route sono in `src/routes/` (`auth.rs`, `scans.rs`, `mod.rs`), la
  persistenza in `src/db.rs` e la conversione degli errori in `src/errors.rs`.
- Ogni richiesta HTTPS in uscita passa per `bomscan-core/src/http.rs`.

I target di fuzzing si trovano in tre workspace Cargo separati sotto
`crates/bomscan-core/`: `fuzz/` (cargo-fuzz), `hfuzz/` (honggfuzz) e `afl/`
(AFL++). Ognuno ha il proprio `Cargo.lock`, così le dipendenze di fuzzing non
entrano mai nel workspace principale.

### Ulteriore documentazione di architettura

La descrizione completa dell'architettura, con le viste di contesto, dei blocchi
costitutivi, di runtime e di deployment, si trova nella
[documentazione arc42](arc42/en/).

## Principi di progettazione

I seguenti principi sono visibili nel codice. Vanno mantenuti a ogni modifica.

- **Input limitato.** I parser rifiutano un file SBOM oltre 50 MiB prima di
  leggerlo, e anche un SBOM con più di 100.000 componenti. Il server limita la
  dimensione delle pagine degli elenchi di scansioni.
- **Output sanificato.** Ogni parser fa passare i nomi dei componenti per
  `sanitize_component_name`, che rimuove le sequenze di path traversal. I corpi
  di fuzzing verificano questo invariante.
- **Un corpo di fuzzing per parser.** `bomscan_core::parser::fuzz_drive`
  contiene una funzione per parser. I quattro motori di fuzzing e la suite
  proptest chiamano la stessa funzione.
- **Fiducia vincolata.** I client HTTP usano rustls con il provider `ring` e si
  fidano solo dei certificati radice di Mozilla inclusi nel binario. L'archivio
  dei certificati del sistema operativo non viene usato.
- **Scritture tramite capability.** Ogni file che bomscan scrive passa per un
  `cap_std::fs::Dir` di `bomscan_core::capfs`. Solo `capfs::open_ambient_dir`
  usa l'autorità ambientale; tutto ciò che sta sotto riceve un `&Dir`, quindi un
  percorso con `..` o un link simbolico che esce dalla directory viene
  rifiutato. Scrivere i nuovi file con `capfs`, non con `std::fs`. SQLite apre
  ancora `vuln.db` tramite il percorso. Il test
  `crates/bomscan-core/tests/capfs_boundary.rs` fallisce con un nuovo uso di
  `std::fs` senza commento `// allow-std-fs: <motivo>`, con una scrittura con
  l'autorità ambientale e con `ambient_authority` fuori da `capfs.rs`
  (skills/rust-path-security).
- **Binari irrobustiti.** Il profilo di release usa LTO completa («fat»), una
  sola unità di generazione del codice, `panic = "abort"` e
  `overflow-checks = true`. Entrambi i binari usano mimalloc in modalità sicura
  come allocatore globale. I target Linux ricevono PIE, Full RELRO e uno stack
  non eseguibile da `.cargo/config.toml`.
- **Prove prima della configurazione.** Un flag di irrobustimento si considera
  valido solo quando un controllo sul binario compilato lo conferma
  (`scripts/verify_elf_hardening.sh`).
- **Offline per impostazione predefinita.** `cargo test` non accede alla rete. I
  test che interrogano servizi online sono marcati `#[ignore]` e si eseguono
  solo su richiesta.

## Convenzioni di codice

### Formattazione e analisi statica

Il repository non ha né `rustfmt.toml` né `clippy.toml`. Si applicano lo stile
predefinito di rustfmt e l'insieme di lint predefinito di Clippy. La CI rifiuta
qualsiasi avviso di Clippy.

Prima di ogni commit, eseguire questi comandi nella radice del repository:

```bash
cargo fmt --check
```

```bash
cargo clippy -- -D warnings
```

### Configurazione dei lint

Il `Cargo.toml` nella radice non ha una tabella `[workspace.lints]`. L'unica
impostazione di lint si trova in `crates/bomscan-core/Cargo.toml`: dichiara
`cfg(kani)` come configurazione attesa, così gli harness di prova di Kani non
attivano l'avviso `unexpected_cfgs`.

### Stile del codice

`CONTRIBUTING.md` stabilisce queste regole:

- Seguire le convenzioni abituali di Rust; `cargo fmt` impone la formattazione.
- Mantenere le funzioni mirate e piccole.
- Preferire una gestione esplicita degli errori a `.unwrap()`.
- Documentare le API pubbliche con commenti di documentazione.

### Hook di pre-commit

Il repository fornisce un hook Git di pre-commit in `.githooks/pre-commit`. In
una prima fase corregge ciò che si può correggere: `cargo fmt --all`,
`cargo clippy --fix`, `cargo update --workspace` e, se installato,
`lineguard --fix`. In una seconda fase interrompe il commit al primo errore di
questi controlli: typos, lineguard, lintscout, `cargo fmt --all --check`,
`cargo check`, `cargo clippy` con `-D warnings`, `cargo test --all-targets`,
`cargo test --doc` e `cargo doc --no-deps`. `.githooks/hooks.env` imposta
`RUST_LINTSCOUT_PATH=crates`.

Per attivare l'hook nel proprio clone:

1. Installare i componenti rustfmt e Clippy.

   ```bash
   rustup component add rustfmt clippy
   ```

2. Indicare a Git la directory degli hook sotto controllo di versione.

   ```bash
   git config core.hooksPath .githooks
   ```

3. Facoltativo: installare `typos`, `lineguard` e `lintscout`. L'hook salta
   `lineguard` e `lintscout` se non sono installati.

Per saltare l'hook in un commit, impostare `SKIP_RUST_HOOKS=1`. L'intestazione
di `.githooks/pre-commit` elenca tutte le altre impostazioni.

### Verifica delle dipendenze

`deny.toml` configura i controlli `advisories` e `bans` di `cargo deny`. Nessun
job di CI li esegue; eseguirli prima di una release:

```bash
cargo deny check advisories bans
```

## Livelli di test

| Livello                        | Strumento                 | Posizione                                     | Eseguito in CI                        |
| ------------------------------ | ------------------------- | --------------------------------------------- | ------------------------------------- |
| Test unitari e di integrazione | `cargo test`              | tutti i crate                                 | `ci.yml`, ogni push e PR              |
| Test basati su proprietà       | proptest                  | `crates/bomscan-core/tests/`                  | `ci.yml`; esecuzione lunga ogni notte |
| Test a risposta nota online    | `cargo test -- --ignored` | `crates/bomscan-cli/tests/`                   | no                                    |
| Fuzzing (libFuzzer)            | cargo-fuzz                | `crates/bomscan-core/fuzz/`                   | `deep-testing.yml`, ogni notte        |
| Fuzzing (honggfuzz)            | cargo-hongg               | `crates/bomscan-core/hfuzz/`                  | `deep-testing.yml`, solo compilazione |
| Fuzzing (AFL++)                | cargo-afl                 | `crates/bomscan-core/afl/`                    | `deep-testing.yml`, solo compilazione |
| Fuzzing (test-fuzz)            | cargo-test-fuzz 8.1.1     | `parser::fuzz_drive::tf_*`                    | `deep-testing.yml`, 60 s per target   |
| Model checking                 | Kani 0.68.0               | `version.rs`, modulo `proofs`                 | `deep-testing.yml`, ogni notte        |
| Comportamento indefinito       | Miri                      | moduli puri di `bomscan-core`                 | `deep-testing.yml`, ogni notte        |
| Test di mutazione              | cargo-mutants             | `bomscan-core`                                | `deep-testing.yml`, soglia del 90 %   |
| Benchmark                      | criterion                 | `crates/bomscan-core/benches/sbom.rs`         | no                                    |
| Contratto dell'API HTTP        | Bruno                     | `test/bruno/`                                 | `ci.yml`                              |
| Rendering dei report e a11y    | Playwright con axe-core   | `test/playwright/`                            | `ci.yml`                              |
| Script di shell                | bash -n, ShellCheck, bats | `scripts/`, `test/bruno/`, `test/playwright/` | `ci.yml`                              |
| Irrobustimento dei binari      | `verify_elf_hardening.sh` | `scripts/`                                    | `ci.yml` e `release.yml`              |

`deep-testing.yml` viene eseguito ogni notte alle 02:17 UTC e su avvio manuale.

[Le sequenze di test](Test_Sequences.it.md) indicano per ogni livello i comandi
eseguibili, il criterio di superamento e l'inventario attuale.

## Eseguire i test unitari, di integrazione e di proprietà

1. Eseguire tutti i test di tutti i target del workspace.

   ```bash
   cargo test --workspace --all-targets
   ```

2. Eseguire i test della documentazione.

   ```bash
   cargo test --workspace --doc
   ```

Le suite proptest eseguono 512 o 1.024 casi in un'esecuzione normale. Per
l'esecuzione lunga del job notturno, impostare `PROPTEST_CASES`:

```bash
PROPTEST_CASES=4096 cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
```

### Test per il codice che usa la rete o `$HOME`

I test unitari vengono eseguiti offline. Tre convenzioni permettono di testare
senza rete il codice che comunica con OSV.dev, NVD, CISA KEV o con il database
locale:

- Ogni client ha una funzione privata che riceve l'indirizzo come parametro:
  `osv::query_batch_at`, `nvd::query_batch_at` (anche le intestazioni della
  richiesta e l'intervallo fra le richieste) e `kev::fetch_kev_lookup_at`. La
  funzione pubblica passa soltanto l'indirizzo reale. I test chiamano la
  funzione `*_at`.
- `vuln::test_http` (solo nelle build di test) offre `serve`, che risponde con
  una risposta HTTP predefinita per ogni connessione su `127.0.0.1` e poi smette
  di restare in ascolto, `response`, che costruisce una tale risposta, e
  `block_on`. Un test per la paginazione, un nuovo tentativo o un errore passa a
  `serve` la sequenza di risposte di cui ha bisogno. Un indirizzo su cui nessuno
  è in ascolto produce un errore di connessione.
- Le funzioni del database che leggono `$HOME` (`default_db_path`, `import`,
  `export`, `info`, `staleness_days`, `lookup_offline`) sono testate in
  `crates/bomscan-core/tests/db_home.rs`. `$HOME` è condiviso dall'intero
  processo, quindi quel file contiene un solo test; non aggiungerne un secondo.

I generatori di report scrivono in un `std::io::Write`. `report::write_report`
riceve l'output e il flusso degli errori, quindi un test genera un report in due
buffer. `render_with_product` passa stdout e stderr. L'override di `colored` è
globale; un test che lo imposta acquisisce il lock `COLOUR` in `report::tests`.

### Test a risposta nota online

I test a risposta nota in `crates/bomscan-cli/tests/known_answer_live.rs`
analizzano piccoli SBOM tramite i servizi online OSV.dev, NVD e CISA KEV.
Verificano che determinate CVE vengano segnalate oppure no.

**NOTICE:** Questi test inviano i nomi e le versioni dei componenti degli SBOM
di test a servizi esterni. Eseguirli solo su un host autorizzato a raggiungere
questi servizi.

```bash
cargo test -p bomscan --test known_answer_live -- --ignored --test-threads=1
```

## Eseguire i motori di fuzzing

I quattro motori testano gli stessi quattro target di parser: `cyclonedx_json`,
`cyclonedx_xml`, `spdx_json` e `spdx_tag_value`. Il corpus iniziale si trova in
`crates/bomscan-core/fuzz/corpus/fuzz_<target>/`. I job di CI dei motori di
fuzzing usano la toolchain nightly.

### cargo-fuzz (libFuzzer)

1. Installare cargo-fuzz.

   ```bash
   cargo install cargo-fuzz --locked
   ```

2. Passare al crate principale.

   ```bash
   cd crates/bomscan-core
   ```

3. Testare un target per un tempo fisso. Questo esempio dura 60 secondi.

   ```bash
   cargo +nightly fuzz run fuzz_cyclonedx_json -- -max_total_time=60
   ```

Un crash viene salvato in `crates/bomscan-core/fuzz/artifacts/`. Il job notturno
testa ogni target per 15 minuti.

### honggfuzz

1. Installare le librerie di sistema (nomi dei pacchetti Debian e Ubuntu).

   ```bash
   sudo apt-get install -y binutils-dev libunwind-dev
   ```

2. Installare cargo-hongg.

   ```bash
   cargo install cargo-hongg --locked
   ```

3. Passare al workspace di honggfuzz.

   ```bash
   cd crates/bomscan-core/hfuzz
   ```

4. Testare un target.

   ```bash
   cargo hongg run hfuzz_cyclonedx_json
   ```

### AFL++

1. Installare cargo-afl.

   ```bash
   cargo install cargo-afl --version 0.18.2 --locked
   ```

2. Passare al workspace di AFL++.

   ```bash
   cd crates/bomscan-core/afl
   ```

3. Compilare AFL++ e i target. `--force` ricompila il runtime LLVM di AFL++
   quando era stato compilato per un'altra nightly di Rust; senza questa
   opzione, `cargo afl config` si ferma con "AFL LLVM runtime was already
   built".

   ```bash
   cargo afl config --build --force && cargo afl build
   ```

4. Testare un target a partire dal corpus iniziale comune.

   ```bash
   cargo afl fuzz -i ../fuzz/corpus/fuzz_spdx_json -o out target/debug/afl_spdx_json
   ```

### test-fuzz

I wrapper di test-fuzz sono `tf_cyclonedx_json`, `tf_cyclonedx_xml`,
`tf_spdx_json` e `tf_spdx_tag_value` in `parser::fuzz_drive`. Il
`cargo-test-fuzz` installato deve avere la stessa versione della dipendenza di
sviluppo `test-fuzz` (8.1.1).

1. Installare cargo-test-fuzz.

   ```bash
   cargo install cargo-test-fuzz --version 8.1.1 --locked
   ```

2. Acquisire il corpus dai file iniziali.

   ```bash
   cargo test -p bomscan-core --lib parser::tests::test_fuzz_wrappers
   ```

3. Testare un wrapper per 60 secondi. cargo-test-fuzz 8 riceve il target come
   ultimo argomento, con il percorso completo; non ha un'opzione `--target`.
   `cargo test-fuzz -p bomscan-core --list` mostra i nomi. `--exit-code`
   disattiva la schermata di AFL++ e termina con 0 quando si raggiunge il limite
   di tempo.

   ```bash
   cargo test-fuzz -p bomscan-core --exact --exit-code --max-total-time 60 parser::fuzz_drive::tf_spdx_json
   ```

## Eseguire le verifiche formali e dinamiche

### Prove con Kani

Gli harness di prova si trovano nel modulo `proofs` di
`crates/bomscan-core/src/version.rs`. Vengono compilati solo con `cfg(kani)`.

1. Installare Kani nella versione fissata.

   ```bash
   cargo install --locked kani-verifier --version 0.68.0
   ```

2. Configurare Kani.

   ```bash
   cargo kani setup
   ```

3. Passare al crate principale.

   ```bash
   cd crates/bomscan-core
   ```

4. Eseguire tutte le prove.

   ```bash
   cargo kani
   ```

### Miri

Miri esegue i moduli puri `version`, `license` e `parser`. Il codice SQLite e di
rete non può essere eseguito con Miri. I test che leggono input molto grandi
sono marcati `#[cfg_attr(miri, ignore)]`.

1. Installare il componente Miri per la toolchain nightly.

   ```bash
   rustup +nightly component add miri
   ```

2. Eseguire i test con Miri.

   ```bash
   MIRIFLAGS=-Zmiri-disable-isolation PROPTEST_CASES=16 cargo +nightly miri test -p bomscan-core --lib -- version:: license:: parser:: --skip auto_generate --skip test_fuzz_wrappers
   ```

### cargo-mutants

La configurazione si trova in `.cargo/mutants.toml`. Usa il profilo Cargo
`mutants` del `Cargo.toml` nella radice ed esegue i test con cargo-nextest.
Esclude i test, i benchmark, i wrapper di fuzzing e le prove Kani. Il job
notturno fallisce se il punteggio di mutazione di `bomscan-core` è inferiore al
90 %.

1. Installare cargo-mutants e cargo-nextest.

   ```bash
   cargo install cargo-mutants cargo-nextest --locked
   ```

2. Eseguire i mutanti del crate principale.

   ```bash
   cargo mutants -p bomscan-core -j 4 --no-shuffle
   ```

I risultati si trovano in `mutants.out/`. Il file `mutants.out/outcomes.json`
contiene il numero di mutanti rilevati, mancati, scaduti e non validi.

Il job notturno calcola il punteggio come rilevati / (rilevati + mancati +
scaduti). I mutanti non validi non contano. Un'esecuzione completa dura circa
un'ora sul runner della CI. Per verificare un solo file in locale, indicarne il
percorso e lasciare che cargo-mutants esegua solo i test della libreria:

```bash
cargo mutants -p bomscan-core --file crates/bomscan-core/src/vuln/nvd.rs -j 2 -- --lib
```

`mutants.out/missed.txt` elenca i mutanti che nessun test ha rilevato. Manca un
test quando un mutante mancato modifica qualcosa che un utente può osservare.
Alcuni mutanti non possono modificare il comportamento, per esempio `|` al posto
di `^` su bit che non si sovrappongono mai; lasciarli così.

## Eseguire i benchmark

I benchmark criterion in `crates/bomscan-core/benches/sbom.rs` misurano i
percorsi critici di una scansione con 10, 100, 1.000 e 10.000 componenti.
Servono a confrontare una modifica con una baseline salvata, su una macchina
scarica. Non vanno usati come condizione per il merge.

1. Salvare una baseline prima della modifica.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --save-baseline before
   ```

2. Apportare la modifica.

3. Confrontare con la baseline.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --baseline before
   ```

## Eseguire le suite end-to-end

### Test dell'API con Bruno

La collezione Bruno in `test/bruno/collections/` verifica il contratto HTTP di
`bomscan-server` in tre cartelle: `auth`, `health` e `scans`. Lo script
`test/bruno/run.sh` non avvia il server. Richiede `node` e `npm` ed esegue la
CLI di Bruno fissata (`@usebruno/cli@3.2.2`) tramite `npm`. Tutte le opzioni
sono nel [riferimento dello script](../test/bruno/run.README.md).

Il server crea `bomscan-server.db` nella propria directory di lavoro e resta in
ascolto sulla porta 3000. Avviarlo in una directory temporanea, così il database
di test non sporca il clone.

1. Compilare il server.

   ```bash
   cargo build --locked -p bomscan-server
   ```

2. Salvare il percorso del repository.

   ```bash
   repo="$(pwd)"
   ```

3. Passare a una nuova directory temporanea.

   ```bash
   cd "$(mktemp -d)"
   ```

4. Avviare il server in background.

   ```bash
   "${repo}/target/debug/bomscan-server" &
   ```

5. Tornare al repository.

   ```bash
   cd "${repo}"
   ```

6. Verificare che il server risponda. L'output atteso è `ok`.

   ```bash
   curl --silent --fail http://127.0.0.1:3000/health
   ```

7. Eseguire la collezione con l'ambiente `development`.

   ```bash
   bash test/bruno/run.sh development
   ```

8. Arrestare il server.

   ```bash
   kill %1
   ```

Il codice di uscita 0 indica che ogni cartella è passata e ha eseguito tutte le
sue richieste. I report JUnit e JSON si trovano in `test/bruno/results/`, salvo
che `BRUNO_RESULTS_DIR` indichi un'altra directory.

### Test dei report con Playwright

La suite Playwright verifica il report HTML e il report EU CRA in Chromium,
Firefox e WebKit: rendering, iniezione di script, assenza di richieste esterne e
WCAG 2.2 AA con axe-core. Lo script `test/playwright/run.sh` costruisce un
database di vulnerabilità di test da `test/fixtures/vuln-db.sql`, genera quattro
report offline, li serve via HTTPS con un certificato di sviluppo locale ed
esegue la suite. Richiede `node`, `sqlite3`, `openssl` e `curl`. Tutte le
opzioni sono nel [riferimento dello script](../test/playwright/run.README.md).

1. Compilare la CLI.

   ```bash
   cargo build --locked -p bomscan
   ```

2. Passare alla directory della suite.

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

5. Verificare i tipi della suite.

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

Il codice di uscita 0 indica che ogni test è passato. Per vedere il report HTML
dell'ultima esecuzione, eseguire `npm run report` in `test/playwright`.

## Eseguire i controlli di shell e di irrobustimento

### Script di shell e test bats associati

Ogni script Bash ha un file di test `.bats` e un file `.README.md` associati. I
file bats richiedono bats 1.5.0 o successivo.

1. Verificare la sintassi degli script.

   ```bash
   bash -n scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

2. Eseguire ShellCheck con tutti i controlli opzionali.

   ```bash
   shellcheck -o all scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

3. Eseguire i test bats.

   ```bash
   bats scripts/verify_elf_hardening.bats test/bruno/run.bats test/playwright/run.bats
   ```

### Controllo dell'irrobustimento ELF

`scripts/verify_elf_hardening.sh` legge gli eseguibili ELF di Linux con
`readelf` e verifica quattro proprietà: PIE, RELRO, Full RELRO e uno stack non
eseguibile. Richiede GNU binutils e funziona su Linux. I dettagli sono nel
[riferimento dello script](../scripts/verify_elf_hardening.README.md).

1. Compilare i binari di release per il target Linux.

   ```bash
   cargo build --release --locked --target x86_64-unknown-linux-gnu -p bomscan -p bomscan-server
   ```

2. Verificare entrambi i binari.

   ```bash
   bash scripts/verify_elf_hardening.sh target/x86_64-unknown-linux-gnu/release/bomscan target/x86_64-unknown-linux-gnu/release/bomscan-server
   ```

Il codice di uscita 0 indica che ogni binario ha superato tutti e quattro i
controlli. Il codice di uscita 1 indica che almeno un controllo è fallito. Il
workflow di release esegue lo stesso controllo su ogni binario Linux prima di
impacchettarlo.

## Avvisi di sicurezza

Gli avvisi di sicurezza sono documenti CSAF 2.1 in
`csaf/<year>/<number>/bomscan-sa-<year>-<number>.json`. Accanto a ogni avviso ci
sono cinque file di checksum, con i suffissi `.sha-256`, `.sha-512`,
`.sha3-512`, `.shake256-512` e `.blake3-512`. Questo repository non contiene
alcuno script che generi avvisi o checksum. Le vulnerabilità vanno segnalate
come descritto nella [politica di sicurezza](../SECURITY.md).

## Processo di contribuzione

La [guida alla contribuzione](../CONTRIBUTING.md) è il riferimento. In breve:

1. Aprire prima una issue per ogni modifica non banale.
2. Fare un fork del repository e creare un branch di funzionalità da `master`.
3. Scrivere test per il nuovo comportamento. Per una correzione di bug,
   aggiungere un test di regressione.
4. Eseguire `cargo fmt`, `cargo clippy -- -D warnings` e `cargo test`.
5. Aprire una pull request che spieghi che cosa è cambiato e perché.

La CI (`.github/workflows/ci.yml`) esegue a ogni pull request i job di
formattazione, Clippy, test, irrobustimento ELF, shell, Bruno e Playwright. Una
pull request deve superarli tutti. Il
[registro delle modifiche](../CHANGELOG.md) elenca le modifiche per versione.

## Documenti correlati

- [README del repository](../README.md)
- [Guida alla contribuzione](../CONTRIBUTING.md)
- [Politica di sicurezza](../SECURITY.md)
- [Registro delle modifiche](../CHANGELOG.md)
- [SBOM di esempio](../examples/README.md)
- [Documentazione di architettura arc42](arc42/en/)

## Riferimenti

Specifiche:

- [Specifica SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/)
- [Panoramica della specifica CycloneDX](https://cyclonedx.org/specification/overview/)
- [Documentazione dell'API di OSV.dev](https://google.github.io/osv.dev/api/)
- [API NVD Vulnerability 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Catalogo CISA delle Known Exploited Vulnerabilities](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/)
- [Specifica OASIS CSAF 2.1](https://docs.oasis-open.org/csaf/csaf/v2.1/)
- [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/)
- [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Strumenti e librerie:

- [Il libro di Cargo](https://doc.rust-lang.org/cargo/)
- [Documentazione di rustfmt](https://rust-lang.github.io/rustfmt/)
- [Documentazione di Clippy](https://doc.rust-lang.org/clippy/)
- [Documentazione di Git (`core.hooksPath`)](https://git-scm.com/doc)
- [Correttore ortografico typos](https://github.com/crate-ci/typos)
- [axum: il framework HTTP del server](https://docs.rs/axum/latest/axum/)
- [rustls: la libreria TLS dei client HTTP](https://docs.rs/rustls/latest/rustls/)
- [mimalloc: l'allocatore e la sua modalità sicura](https://github.com/microsoft/mimalloc)
- [Il libro di proptest](https://proptest-rs.github.io/proptest/)
- [Rust Fuzz Book: cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)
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
- [Manuale di curl](https://curl.se/docs/manpage.html)

Documenti correlati in questo repository:

- [Sequenze di test](Test_Sequences.it.md)
- [Riferimento di bomscan: comandi, opzioni e API HTTP](../REFERENCE.md)
- [Guida per l'utente](User_Guide.it.md)
- [Guida per l'amministratore](Administrator_Guide.it.md)
- [Guida ai contributi](../CONTRIBUTING.md)
- [Documentazione di architettura arc42](arc42/en/)
