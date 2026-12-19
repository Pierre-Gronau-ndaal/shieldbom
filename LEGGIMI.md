# bomscan

[English](README.md) · [Deutsch](LIESMICH.md) · [Français](LISEZMOI.md) ·
[Español](LEEME.md) · [Italiano](LEGGIMI.md)

bomscan è uno scanner di vulnerabilità per SBOM e un verificatore di licenze a
riga di comando, pensato per i team che rilasciano software embedded e IoT.

[![CI](https://github.com/Pierre-Gronau-ndaal/shieldbom/actions/workflows/ci.yml/badge.svg)](https://github.com/Pierre-Gronau-ndaal/shieldbom/actions/workflows/ci.yml)
[![Licenza](https://img.shields.io/github/license/Pierre-Gronau-ndaal/shieldbom)](https://github.com/Pierre-Gronau-ndaal/shieldbom/blob/master/LICENSE)

![Demo di bomscan: analisi di uno SBOM di esempio in un terminale](assets/demo.gif)

bomscan legge i file SBOM (SPDX, CycloneDX), confronta i componenti con le
vulnerabilità note e rileva i conflitti di licenza. È un singolo binario. È
pensato per i team embedded e IoT che lavorano con catene di fornitura C/C++,
dipendenze cross-compilate e ambienti di build isolati dalla rete.

Questo repository è un fork di
[kazu11max17/shieldbom](https://github.com/kazu11max17/shieldbom) di Kazuma
Koga. Il progetto originale si chiama ShieldBOM; questo fork è stato rinominato
bomscan.

## Funzionalità

- **Lettura degli SBOM**: SPDX 2.3 (JSON, tag-value) e CycloneDX da 1.4 a 1.7
  (JSON, XML).
- **Ricerca delle vulnerabilità**: OSV.dev tramite PURL, NVD tramite CPE o
  parola chiave, con la gravità CVSS e il catalogo CISA KEV. Nelle analisi
  online, una richiesta fallita o impossibile viene segnalata come tale, mai
  come «nessuna vulnerabilità».
- **Rilevamento dei conflitti di licenza**: segnala le combinazioni
  incompatibili note, per esempio GPL-3.0 insieme a codice proprietario.
- **Formati di output**: tabella nel terminale, JSON, SARIF 2.1.0, HTML e un
  rapporto di preparazione al CRA dell'UE.
- **Modalità offline**: analizza su un'istantanea locale del database.
  Un'analisi offline copre meno di un'analisi online (vedere «Analisi online e
  offline» in «Utilizzo»).
- **Binario singolo**: il workflow di rilascio produce archivi per Linux, macOS
  e Windows.
- **Codici di uscita per la CI**: un codice di uscita diverso da zero fa fallire
  la build quando ci sono risultati pari o superiori alla soglia di gravità.

### Formati SBOM supportati

| Standard  | Versioni           | Tipi di file                      |
| --------- | ------------------ | --------------------------------- |
| SPDX      | 2.3                | `.spdx.json`, `.spdx` (tag-value) |
| CycloneDX | 1.4, 1.5, 1.6, 1.7 | `.cdx.json`, `.cdx.xml`           |

Da ogni componente CycloneDX di primo livello bomscan legge nome, versione,
purl, CPE, fornitore, licenze e (solo in JSON) hash. I componenti annidati e
`metadata.component` non vengono ancora letti. Gli altri campi, compresi quelli
aggiunti in CycloneDX 1.6 e 1.7, vengono ignorati. In CycloneDX XML le
espressioni di licenza (`<expression>`, e `<expression-detailed>` aggiunto nella
1.7) non vengono ancora lette: le licenze scritte così risultano mancanti e non
vengono verificate. Un file CycloneDX la cui versione manca o non è in tabella
viene letto allo stesso modo e mostrato come «CycloneDX 1.4».

### Perché bomscan

La maggior parte degli strumenti SCA è pensata per applicazioni web ed
ecosistemi di container. Il software embedded ha altre lacune:

- **Le catene di fornitura C/C++ sono poco visibili.** Conan e vcpkg supportano
  gli SBOM in modo limitato, i binari dei fornitori arrivano senza metadati e la
  maggior parte degli strumenti si aspetta alberi di dipendenze npm, pip o
  Maven.
- **Gli ambienti isolati sono comuni.** I server di build di fabbrica, i sistemi
  di CI del settore automobilistico e gli ambienti classificati non possono
  interrogare un'API cloud a ogni build.
- **Il costo è un ostacolo.** Gli strumenti commerciali con una vera copertura
  embedded hanno prezzi per grandi aziende. bomscan è libero e open source.

## Installazione

Il repository principale è
[vPierre/ndaal_public_bomscan su GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan).
[Pierre-Gronau-ndaal/shieldbom su GitHub](https://github.com/Pierre-Gronau-ndaal/shieldbom)
è un mirror. Le release su GitLab sono le release di riferimento.

### Da crates.io

Questo fork pubblica la CLI su crates.io come `bomscan` e la libreria come
`bomscan-core`. `cargo install` compila il binario dai sorgenti: servono quindi
una toolchain Rust e un compilatore C:

```bash
cargo install bomscan --locked
```

Il progetto originale pubblica la propria CLI su crates.io come `shieldbom`.
Quel pacchetto è compilato dal repository originale, non da questo fork:
versione e contenuto possono quindi differire da questo branch.

```bash
cargo install shieldbom --locked
```

`bomscan-server` non è pubblicato su crates.io. Compilarlo dai sorgenti.

### Binari precompilati

Ogni
[release su GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases)
contiene un binario `bomscan-<version>-<target>` per ciascun target elencato in
«Compatibilità», con il suffisso `.exe` su Windows. Ogni binario ha cinque file
di checksum: `.sha-256`, `.sha-512`, `.sha3-512`, `.blake3-512` e
`.shake256-512`. Il file `bomscan-<version>-SHA256SUMS.txt` elenca i checksum
SHA-256 di tutti i binari della release.

Scaricare il binario per il proprio target e l'elenco dei checksum, verificare
il binario ed eseguirlo:

```bash
version=0.3.9
target=x86_64-unknown-linux-musl
base="https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases/v${version}/downloads"
curl -fLO "${base}/bomscan-${version}-${target}"
curl -fLO "${base}/bomscan-${version}-SHA256SUMS.txt"
grep " bomscan-${version}-${target}\$" "bomscan-${version}-SHA256SUMS.txt" | sha256sum -c -
chmod +x "bomscan-${version}-${target}"
"./bomscan-${version}-${target}" --version
```

Su macOS usare `shasum -a 256 -c -` al posto di `sha256sum -c -`. Proseguire
solo se la verifica stampa `OK`. Gli strumenti di rilascio e il file cumulativo
dei checksum `release/SHA256SUMS` sono descritti in
[release/README.md](release/README.md).

Il mirror su GitHub contiene ancora il workflow `.github/workflows/release.yml`.
Produce archivi tar e zip per quattro target quando viene inviato un tag `v*` e
li pubblica senza checksum né firme. Usare invece la release su GitLab.

### `cargo binstall`

[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) scarica dalla
release su GitLab il binario precompilato per il target dell'host. Se nessun
binario corrisponde al target dell'host, compila dai sorgenti:

```bash
cargo binstall bomscan
```

`cargo binstall` non controlla i file di checksum. Per verificare il binario,
seguire i passi in «Binari precompilati».

### Compilazione dai sorgenti

Prerequisiti:

- Git.
- Una toolchain Rust con Cargo. La CI compila con la toolchain stabile attuale;
  il workspace non dichiara una versione minima di Rust.
- Un compilatore C. SQLite (incluso) e il provider TLS `ring` compilano codice
  C.

```bash
git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
cd ndaal_public_bomscan
cargo build --release --locked -p bomscan
./target/release/bomscan --version
```

Il binario si trova in `target/release/bomscan`. Per copiarlo in
`$HOME/.cargo/bin`, eseguire questo comando dalla stessa directory:

```bash
cargo install --locked --path crates/bomscan-cli
```

### Aggiornamento automatico

`bomscan` 0.3.7 e successive può sostituirsi con la release stabile più recente
di GitLab. La versione 0.3.6 e precedenti non possono aggiornarsi da sole:
installare una volta la nuova versione con uno dei metodi sopra.

```bash
bomscan --check-update   # report whether a newer release exists, then exit
bomscan --self-update    # download, verify and install it, then exit
```

Le due opzioni agiscono, stampano una riga ed escono; un comando indicato
insieme a esse non viene eseguito. Non usarle insieme (codice di uscita 2).

| Codice di uscita | Significato                                                                                                  |
| ---------------- | ------------------------------------------------------------------------------------------------------------ |
| 0                | Aggiornato, aggiornamento installato o server di aggiornamento non raggiungibile (nulla è stato modificato). |
| 1                | `--self-update` è fallito; il binario installato non è stato modificato.                                     |
| 3                | `--self-update` è disattivato per policy.                                                                    |
| 10               | `--check-update`: è disponibile una release più recente.                                                     |

Un errore di rete non fa mai fallire `--check-update`: il comando segnala che il
server di aggiornamento non era raggiungibile ed esce con 0.

`--self-update` scarica il binario per il target dell'eseguibile in uso. Solo i
target in «Compatibilità» hanno un binario di release. Un binario compilato per
un altro target, ad esempio con `cargo install` su Linux (`-linux-gnu`) o
Windows (`-windows-msvc`), non può aggiornarsi da solo ed esce con 1. Installare
invece un binario di release, oppure aggiornarlo con
`cargo install bomscan --locked`.

**Modello di fiducia.** Il download sostituisce l'eseguibile solo dopo che il
suo SHA-256 corrisponde alla riga del suo nome di file esatto in
`bomscan-<version>-SHA256SUMS.txt` della stessa release. Questo prova
l'integrità, non l'autenticità: chi può modificare la release può modificare
anche il suo file di checksum. La release non è firmata.

Per disattivarlo, ad esempio in un'installazione gestita da pacchetti o
bloccata, usare `--no-self-update` o impostare `BOMSCAN_NO_SELF_UPDATE=1` (`1`,
`true`, `yes` e `on` valgono come vero). `--check-update` resta disponibile.
Tutte le opzioni di aggiornamento sono in [REFERENCE.md](REFERENCE.md).

## Avvio rapido

Validare e analizzare lo SBOM di esempio incluso nel repository. Eseguire questi
comandi dalla radice del repository, dopo la compilazione:

```bash
./target/release/bomscan validate examples/smart-gateway-firmware.spdx.json
./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json
```

L'analisi interroga OSV.dev, NVD e il catalogo CISA KEV, quindi richiede
l'accesso alla rete. Per una prima esecuzione passo per passo, vedere
[QUICKSTART.md](QUICKSTART.md).

Esempio di output, abbreviato:

```text
$ bomscan scan examples/smart-gateway-firmware.spdx.json

bomscan Scan Results
File: examples/smart-gateway-firmware.spdx.json
Format: SPDX 2.3 (JSON)
Components: 9

  15 Critical  43 High  44 Medium  7 Low
  21 of the 114 findings are unconfirmed (it could not be confirmed from NVD's data whether this version is affected); check whether they apply.

Vulnerabilities
--------------------------------------------------------------------------------
  [LOW] CVE-2025-46394 busybox @ 1.36.0
    In tar in BusyBox through 1.37.0, a TAR archive can have filenames hidden from a listing through the...
  [MEDIUM] CVE-2025-60876 busybox @ 1.36.0
    BusyBox wget thru 1.3.7 accepted raw CR (0x0D)/LF (0x0A) and other C0 control bytes in the HTTP requ...
  ...

License Issues
--------------------------------------------------------------------------------
  [Copyleft] busybox @ 1.36.0 - Copyleft license 'GPL-2.0-only' detected
             - may conflict with proprietary distribution
```

Questa analisi ha dato 114 risultati a novembre 2026: i 109 contati sopra più 5
senza punteggio di gravità. I numeri cambiano con l'aggiornamento dei database.
Tre dei nove componenti (`freertos`, `lwip`, `cjson`) non hanno CPE in questo
SBOM, quindi i loro 32 risultati provengono dalla ricerca per parola chiave. Per
21 di essi NVD non ha ancora analizzato quali prodotti e versioni siano
interessati, perciò sono marcati come non confermati. Un controllo manuale di
questi 21 a novembre 2026 ha rilevato che 6 erano pertinenti, 12 riguardavano
altri prodotti o altre versioni e 3 non si potevano stabilire dalla descrizione.

## Utilizzo

### `scan`: analizzare uno SBOM per vulnerabilità e problemi di licenza

```bash
# Basic scan (table output, severity >= medium)
bomscan scan product.spdx.json

# JSON output for CI pipelines
bomscan scan product.spdx.json --format json

# SARIF output for GitHub Code Scanning / IDE integration
bomscan scan product.cdx.xml --format sarif > results.sarif

# Only fail on critical/high severity
bomscan scan product.cdx.json --severity high

# Also query NVD for every component
bomscan scan product.cdx.json --nvd

# Write an SVG badge after the scan
bomscan scan product.cdx.json --badge bomscan-badge.svg
```

`--severity` accetta `critical`, `high`, `medium` (predefinito), `low` e `none`.

### `validate`: verificare formato e completezza di uno SBOM

```bash
bomscan validate vendor-sbom.cdx.json
```

### `db`: gestire il database locale delle vulnerabilità

```bash
# Download or update the local database
bomscan db update

# Show database status
bomscan db info

# Copy the database to a file for an air-gapped host, and load it there
bomscan db export vuln-snapshot.db
bomscan db import vuln-snapshot.db
```

### `init`: generare una configurazione di CI

```bash
bomscan init --ci github
```

`init` scrive `.github/workflows/bomscan.yml` (`--ci github`, il valore
predefinito) oppure `gitlab-bomscan.yml` (`--ci gitlab`), e sempre
`bomscan.toml`. `--ci none` scrive solo `bomscan.toml`. I file esistenti vengono
mantenuti, salvo con `--force`. La CLI attuale non legge `bomscan.toml`.

### Codici di uscita

| Codice | Significato                                                                                                                                  |
| ------ | -------------------------------------------------------------------------------------------------------------------------------------------- |
| 0      | Nessun problema sopra la soglia di gravità                                                                                                   |
| 1      | Rilevate vulnerabilità o conflitti di licenza                                                                                                |
| 2      | Errore di input (SBOM malformato, file mancante) o analisi incompleta (almeno una richiesta di vulnerabilità fallita); ha la precedenza su 1 |

`--check-update` e `--self-update` hanno i propri codici di uscita; vedere
«Aggiornamento automatico».

### Formati di output

- **Tabella** (predefinito): un riepilogo leggibile nel terminale, con i
  conteggi per gravità e i componenti interessati.
- **JSON** (`--format json`): un rapporto strutturato per strumenti a valle e
  dashboard.
- **SARIF** (`--format sarif`): SARIF 2.1.0 per GitHub Code Scanning, VS Code e
  altri strumenti SARIF.
- **HTML** (`--format html`): un rapporto autonomo da condividere.
- **CRA** (`--format cra`): un rapporto HTML riferito all'allegato I del CRA
  dell'UE (vedere sotto).

### Dove viene cercato ogni componente

- **PURL per cui [OSV.dev](https://osv.dev/) ha dati**: OSV.dev. Copre gli
  ecosistemi dei linguaggi (`pkg:cargo`, `pkg:npm`, `pkg:pypi`, `pkg:maven`,
  `pkg:golang`, `pkg:nuget`, `pkg:gem`, `pkg:composer`, `pkg:hex`, `pkg:pub`,
  `pkg:cran`, `pkg:swift`, `pkg:hackage`, `pkg:bitnami`) e le distribuzioni
  `pkg:deb/debian`, `pkg:deb/ubuntu`, `pkg:rpm/redhat`, `pkg:rpm/rocky-linux` e
  `pkg:rpm/suse`. OSV.dev indicizza Debian e Ubuntu per pacchetto *sorgente*
  (`openssl`, `zlib`), non per pacchetto binario (`libssl3`, `zlib1g`). Quando
  una PURL `pkg:deb` ha il qualificatore `upstream` (come lo emette Syft),
  OSV.dev viene interrogato per quel pacchetto sorgente. Senza di esso il
  pacchetto sorgente è sconosciuto: il componente viene cercato anche in NVD, e
  i risultati per i pacchetti binari possono comunque mancare. Se un componente
  di questo tipo non ha risultati, viene segnalato come non verificato e il
  rapporto CRA non assegna `PASS` alla voce sulle vulnerabilità (il codice di
  uscita non cambia). Il qualificatore `distro` non viene inviato a OSV.dev,
  quindi i risultati coprono tutte le release della distribuzione e alcuni
  possono essere già corretti nella release distribuita.
- **Tutto il resto**: [NVD](https://nvd.nist.gov/), tramite CPE se lo SBOM la
  contiene, altrimenti tramite parola chiave. Rientrano qui le PURL `pkg:deb`
  senza qualificatore `upstream` (oltre a OSV.dev), i componenti senza PURL,
  `pkg:generic` (comune negli SBOM embedded), `pkg:github`, `pkg:conan`,
  `pkg:apk` e altre distribuzioni come OpenWrt, Raspbian, CentOS o Fedora. Le
  corrispondenze per parola chiave sono imprecise: possono includere falsi
  positivi e perdere vulnerabilità. Una corrispondenza per parola chiave è
  marcata come non confermata quando NVD non ha dati di prodotto o versione per
  la CVE, o quando NVD la associa solo a un prodotto dal nome simile (per
  esempio `openssl.js` o `openssl-feedstock`). I risultati non confermati
  contano comunque per il codice di uscita. Aggiungere CPE allo SBOM migliora i
  risultati.
- `--nvd` interroga NVD per ogni componente, oltre a OSV.dev.

NVD limita la frequenza delle richieste: circa 6,5 secondi per componente senza
chiave API. Impostare `BOMSCAN_NVD_API_KEY`
([richiedere una chiave](https://nvd.nist.gov/developers/request-an-api-key))
rende le richieste a NVD circa dieci volte più rapide.

### Analisi online e offline

**Nelle analisi online, una richiesta fallita non viene mai segnalata come
«nessuna vulnerabilità».** Se una richiesta fallisce (errore di rete, limite di
frequenza, errore dell'API, risultato troppo grande per essere letto per intero)
o un componente non può essere interrogato, l'analisi viene marcata
`SCAN INCOMPLETE` in tutti i formati di output. I componenti interessati vengono
elencati (i primi 50 nei rapporti, i primi 10 su stderr, con il conteggio dei
restanti), il codice di uscita è 2 e il rapporto CRA non assegna `PASS` alla
voce sulle vulnerabilità. In SARIF questo compare come
`invocations[].executionSuccessful: false`, con una notifica per ogni richiesta
fallita elencata.

Questo non vale per `--offline`. Un'analisi offline conosce solo il contenuto
dell'istantanea locale, non consulta il catalogo CISA KEV e non segnala i
componenti per cui l'istantanea non ha dati. I rapporti HTML e CRA offline e il
badge lo indicano invece di mostrare un risultato pulito. Un risultato offline
pulito significa «nulla trovato nell'istantanea», non «analisi completa».

`bomscan db update` riempie `~/.bomscan/vuln.db` da OSV.dev con un elenco fisso
di pacchetti iniziali. Non è una copia completa di OSV.dev né di NVD. Se un
pacchetto non può essere scaricato per intero, l'aggiornamento lo segnala,
termina con il codice di uscita 2 e mantiene la data dell'ultimo aggiornamento
completo. Un'analisi offline rifiuta un database vecchio di 30 giorni o più,
salvo con `--allow-stale`.

```bash
bomscan db update
bomscan scan --offline product.spdx.json
```

### Rapporto sul Cyber Resilience Act dell'UE

Il
[EU Cyber Resilience Act (Regulation 2024/2847)](https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng)
è entrato in vigore il 10 dicembre 2024. L'obbligo dell'articolo 14 di segnalare
le vulnerabilità attivamente sfruttate e gli incidenti gravi si applica
dall'**11 settembre 2026**. I principali obblighi dei fabbricanti si applicano
dall'**11 dicembre 2027**.

Il regolamento impone ai fabbricanti di individuare e documentare le
vulnerabilità e i componenti dei prodotti con elementi digitali, anche redigendo
uno SBOM (allegato I, parte II). bomscan aiuta in una parte di questo lavoro:
l'individuazione delle vulnerabilità a partire dallo SBOM e la documentazione
dei componenti. La piena conformità al CRA comporta più obblighi di quanti un
singolo strumento possa coprire.

`--format cra` genera un rapporto HTML che riferisce l'analisi dello SBOM ai
riferimenti dell'allegato I del CRA, con una lista di controllo e le evidenze di
ogni stato:

```bash
bomscan scan sbom.spdx.json --format cra \
  --product-name "Smart Gateway" \
  --product-version "2.4.1" \
  --manufacturer "Acme Industrial GmbH" \
  --support-period "5 years from 2026-01-01" \
  --update-mechanism "Signed OTA updates over HTTPS" \
  > cra-report.html
```

Le opzioni CRA sono facoltative. Se manca `--product-name`, `--product-version`
o `--manufacturer`, la CLI emette un avviso e il rapporto riporta il banner
**DRAFT — NOT FOR COMPLIANCE USE**. Un rapporto senza identificazione del
prodotto non può servire come documentazione tecnica ai sensi dell'allegato VII.

**Questo rapporto è un input per il lavoro di conformità, non una valutazione
della conformità.** La valutazione della conformità è una procedura giuridica ai
sensi dell'articolo 32 e dell'allegato VIII, svolta dal fabbricante o da un
organismo notificato, non da uno strumento. Il rapporto stesso lo dichiara.

| Stato    | Significato                                                                 |
| -------- | --------------------------------------------------------------------------- |
| `PASS`   | Determinabile dallo SBOM e soddisfatto                                      |
| `FAIL`   | Determinabile dallo SBOM e non soddisfatto                                  |
| `REVIEW` | Esistono risultati che lo strumento non può valutare; decide il fabbricante |
| `N/A`    | Non determinabile da uno SBOM; richiede una dichiarazione del fabbricante   |

- **La gravità non è la sfruttabilità.** L'allegato I, parte I, punto 2, lettera
  a, riguarda le vulnerabilità *sfruttabili note*. In un'analisi online, `PASS`
  viene assegnato solo se non sono state trovate vulnerabilità note e tutte le
  richieste sono riuscite. Una voce del
  [catalogo CISA KEV](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
  dà `FAIL`; gli altri risultati, e ogni analisi incompleta, danno `REVIEW`. Con
  `--offline` questa voce è sempre `REVIEW`.
- **Eseguire un'analisi non è un processo.** «Processo di gestione delle
  vulnerabilità in atto» è sempre `N/A`. L'allegato I, parte II richiede una
  correzione senza ritardo e test regolari, cosa che nessuna singola analisi
  dimostra.

### Verificare il proprio scanner

Un'analisi che riporta «0 vulnerabilità» potrebbe non essere riuscita a cercare
nulla. Gli SBOM in
[`crates/bomscan-cli/tests/fixtures/known-answer/`](crates/bomscan-cli/tests/fixtures/known-answer/)
contengono componenti con vulnerabilità note, per esempio
`pkg:generic/openssl@3.0.8`, interessato da CVE-2023-2650. Passarli in ogni
scanner in uso. Se una CVE nota non compare e non c'è alcun avviso, lo scanner
non vede quel tipo di componente.

### Limitazioni

- Nessuna generazione di SBOM da binari o firmware.
- Le versioni sono confrontate come semver, con la gestione dei suffissi
  letterali in stile OpenSSL (`1.0.1g`). Le versioni in quattro parti
  (`1.2.3.4`) e quelle basate su date non vengono confrontate correttamente.
- Le regole sui conflitti di licenza sono un insieme predefinito; le politiche
  personalizzate non sono supportate.
- I metadati del rapporto CRA vengono passati a ogni invocazione; non esiste un
  profilo di prodotto salvato.
- `scan --db <path>` è accettato ma non ancora usato: le analisi usano sempre
  `~/.bomscan/vuln.db`.
- Un'analisi offline senza database locale si interrompe con un errore e il
  codice di uscita 1, lo stesso dei risultati. `bomscan db info` mostra se il
  database esiste.

## Lingue dell'interfaccia grafica supportate

bomscan non ha un'interfaccia grafica: è uno strumento a riga di comando e
un'API HTTP, entrambi in inglese, e i rapporti HTML e CRA sono generati in
inglese. Questa sezione è vuota di proposito.

## Configurazione

| Impostazione             | Tipo                 | Valore predefinito          | Scopo                                                 |
| ------------------------ | -------------------- | --------------------------- | ----------------------------------------------------- |
| `BOMSCAN_NVD_API_KEY`    | variabile d'ambiente | non impostata               | Chiave API di NVD; alza il limite di frequenza di NVD |
| `BOMSCAN_API_KEY`        | variabile d'ambiente | non impostata               | Chiave API per `scan --sync` (o `--api-key`)          |
| `BOMSCAN_SERVER_URL`     | variabile d'ambiente | `https://api.shieldbom.com` | Server per `scan --sync` (o `--server`)               |
| `~/.bomscan/vuln.db`     | file                 | creato da `db update`       | Database locale delle vulnerabilità per `--offline`   |
| `BOMSCAN_NO_SELF_UPDATE` | variabile d'ambiente | non impostata               | `1` disattiva `--self-update` (o `--no-self-update`)  |

Tutte le impostazioni e le opzioni sono in [REFERENCE.md](REFERENCE.md) e nella
[guida per l'amministratore](documentation/Administrator_Guide.md).

## Sicurezza

- Un'analisi online invia gli identificatori dei componenti (PURL, CPE, oppure
  nome e versione) a `api.osv.dev` e `services.nvd.nist.gov`, e scarica il
  catalogo CISA KEV da `www.cisa.gov`. Usare `--offline` quando il contenuto
  dello SBOM non deve lasciare la macchina.
- `scan --sync` carica i risultati dell'analisi sul server indicato da
  `--server` (`https://api.shieldbom.com` per impostazione predefinita). Senza
  `--sync` non viene caricato nulla.
- `init`, `--badge`, `db export` e `db import` scrivono solo nella directory di
  destinazione: un percorso con `..` o un link simbolico che ne esce viene
  rifiutato, non seguito. `db import` sostituisce `~/.bomscan/vuln.db` in modo
  atomico.
- `--check-update` e `--self-update` contattano `gitlab.com` via HTTPS, e solo
  quando viene indicata una delle due opzioni; `bomscan` non cerca mai
  aggiornamenti da solo. Un aggiornamento automatico è verificato contro
  l'elenco SHA-256 della stessa release, che non è una firma. Vedere
  «Aggiornamento automatico».
- I binari usano l'allocatore mimalloc in modalità sicura. La CI e il workflow
  di rilascio verificano PIE, Full RELRO e NX sui binari Linux con
  [`scripts/verify_elf_hardening.sh`](scripts/verify_elf_hardening.sh).
- Gli avvisi di sicurezza in formato CSAF 2.1 si trovano in [`csaf/`](csaf/).
- Per segnalare una vulnerabilità, vedere [SECURITY.md](SECURITY.md).

## Compatibilità

La release su GitLab contiene binari precompilati per questi target:

| Sistema | Architettura | Target triple                |
| ------- | ------------ | ---------------------------- |
| Linux   | x86_64       | `x86_64-unknown-linux-musl`  |
| Linux   | arm64        | `aarch64-unknown-linux-musl` |
| macOS   | x86_64       | `x86_64-apple-darwin`        |
| macOS   | arm64        | `aarch64-apple-darwin`       |
| Windows | x86_64       | `x86_64-pc-windows-gnu`      |
| Windows | arm64        | `aarch64-pc-windows-gnullvm` |

Il workflow `release.yml` del mirror su GitHub produce archivi per
`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-musl`, `aarch64-apple-darwin`
e `x86_64-pc-windows-msvc`.

La CI esegue i test solo su `ubuntu-latest`. Gli altri target si compilano dai
sorgenti ovunque siano disponibili Rust e un compilatore C, ma non sono testati.

## Documentazione

- [QUICKSTART.md](QUICKSTART.md): la prima analisi, passo per passo.
- [Guida per l'utente](documentation/User_Guide.md): analisi, rapporti e uso
  nella CI.
- [Guida per l'amministratore](documentation/Administrator_Guide.md):
  installazione, database, server ed esercizio.
- [Guida alla risoluzione dei problemi](documentation/Troubleshooting_Guide.md):
  errori comuni e loro cause.
- [Guida per gli sviluppatori](documentation/Developer_Guide.md): architettura,
  test e strumenti.
- [Architettura (arc42)](documentation/arc42/en/): la documentazione
  dell'architettura.
- [Wiki del codice](documentation/wiki/en/overview.md): dove si trova ogni parte
  del codice e come le parti si collegano; la
  [mappa del codice](documentation/wiki/en/codemap.md) procede directory per
  directory.
- [REFERENCE.md](REFERENCE.md): comandi, opzioni, endpoint dell'API e codici di
  uscita.
- [structure.md](structure.md): la struttura del repository.
- [CHANGELOG.md](CHANGELOG.md): le modifiche di ogni release.

## Sviluppo

```bash
cargo build --workspace
cargo test --workspace --all-targets
cargo fmt --check
cargo clippy -- -D warnings
```

Sono i comandi eseguiti dalla CI.

Il workspace contiene tre crate: `crates/bomscan-core` (parser, ricerca,
rapporti), `crates/bomscan-cli` (il binario `bomscan`) e `crates/bomscan-server`
(un'API HTTP). Oltre ai test unitari e di integrazione, il repository contiene
test di proprietà, target di fuzzing, prove Kani, esecuzioni Miri, test di
mutazione, benchmark, una suite API Bruno (`test/bruno`) e una suite di rapporti
Playwright (`test/playwright`). I fuzzer, Kani, Miri e i test di mutazione
vengono eseguiti ogni notte in `.github/workflows/deep-testing.yml`; il
punteggio di mutazione di `bomscan-core` deve essere pari o superiore al 90 %.
La [guida per gli sviluppatori](documentation/Developer_Guide.md) spiega come
eseguirli.

## Contribuire

I contributi sono benvenuti. Leggere [CONTRIBUTING.md](CONTRIBUTING.md) prima di
aprire una *pull request*. [AUTHORS.md](AUTHORS.md) elenca gli autori e
[MAINTAINERS.md](MAINTAINERS.md) i manutentori attuali. In caso di dubbi
sull'adeguatezza di una modifica al progetto, aprire prima una issue.

### Roadmap

Il lavoro riguarda ora la precisione delle richieste: meno falsi positivi e
omissioni, e rendere visibile quando una richiesta non è stata possibile. Idee
**non pianificate**, che verranno riprese solo su richiesta degli utenti:
integrazione con Yocto e Buildroot, generazione di SBOM dai binari, integrazioni
CI/CD e una dashboard web. Se una di queste è importante, aprire una issue.

## Licenza

Distribuito con la Apache License, Version 2.0 (`Apache-2.0`). Vedere
[LICENSE](LICENSE).

Salvo diversa indicazione esplicita, ogni contributo inviato intenzionalmente
per l'inclusione in questo progetto, come definito dalla licenza Apache-2.0, è
concesso alle stesse condizioni, senza termini o condizioni aggiuntivi.
