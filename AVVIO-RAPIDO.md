# Avvio rapido di bomscan

Questa guida compila bomscan dai sorgenti ed esegue una prima verifica e una
prima analisi dello SBOM di esempio incluso nel repository.

## Prerequisiti

- Git.
- Una toolchain Rust con Cargo. La CI usa la toolchain stabile attuale. Il
  workspace non dichiara una versione minima di Rust.
- Un compilatore C. SQLite (incluso) e il provider TLS `ring` compilano codice
  C.
- Accesso di rete a GitLab e crates.io per la compilazione.
- Accesso di rete a `api.osv.dev`, `services.nvd.nist.gov` e `www.cisa.gov` per
  un'analisi online.

Questi passaggi non richiedono diritti di amministratore.

## Installazione

1. Clonare il repository ed entrare nella directory:

   ```bash
   git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
   cd ndaal_public_bomscan
   ```

2. Compilare il binario `bomscan`:

   ```bash
   cargo build --release --locked -p bomscan
   ```

   La compilazione scrive il binario in `target/release/bomscan`.

### Altri metodi di installazione

I primi passi usano lo SBOM di esempio del repository clonato: clonarlo anche
quando si usa uno di questi metodi. Eseguire poi `bomscan` al posto di
`./target/release/bomscan`.

- Installare da crates.io. Cargo compila il binario dai sorgenti:

  ```bash
  cargo install bomscan --locked
  ```

- Installare il binario precompilato dalla
  [release su GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases)
  con [cargo-binstall](https://github.com/cargo-bins/cargo-binstall):

  ```bash
  cargo binstall bomscan
  ```

- Scaricare il binario precompilato dalla release su GitLab e verificarlo con
  `bomscan-0.3.8-SHA256SUMS.txt` tramite `sha256sum -c` (Linux) o
  `shasum -a 256 -c` (macOS). La sezione «Installazione» del README mostra i
  comandi.

## Verificare l'installazione

Mostrare la versione:

```bash
./target/release/bomscan --version
```

Il comando stampa il nome e la versione, per esempio `bomscan 0.3.8`.

## Primi passi

1. Verificare lo SBOM di esempio. Questo passaggio non usa la rete:

   ```bash
   ./target/release/bomscan validate examples/smart-gateway-firmware.spdx.json
   ```

   Il comando stampa `Valid SPDX 2.3 (JSON) with 9 components`.

2. Analizzare lo SBOM di esempio. Questo passaggio usa la rete:

   ```bash
   ./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json
   ```

   Il comando mostra le vulnerabilità e i problemi di licenza in una tabella.
   L'esempio contiene componenti con vulnerabilità note, quindi il comando
   termina con il codice di uscita 1. Il codice di uscita 2 indica che una
   richiesta è fallita e che l'analisi è incompleta.

3. Scrivere il risultato in formato JSON in un file:

   ```bash
   ./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json --format json > scan.json
   ```

## Configurazione

Senza chiave API di NVD, ogni richiesta a NVD richiede circa 6,5 secondi per
componente. Per accelerarle, impostare la chiave prima dell'analisi:

```bash
export BOMSCAN_NVD_API_KEY="<your-nvd-api-key>"
```

Sostituire `<your-nvd-api-key>` con la chiave inviata da NVD.

## Passi successivi

- [README.md](README.md): funzionalità, formati di output e analisi offline.
- [Guida per l'utente](documentation/User_Guide.md): analisi, rapporti e uso
  nella CI.
- [Guida per l'amministratore](documentation/Administrator_Guide.md):
  installazione, database e server.
- [Guida alla risoluzione dei problemi](documentation/Troubleshooting_Guide.md):
  errori comuni.
- [REFERENCE.md](REFERENCE.md): tutti i comandi, le opzioni e i codici di
  uscita.

## Disinstallazione

Per rimuovere il software, eliminare la directory clonata
`ndaal_public_bomscan`. Se l'installazione è avvenuta con `cargo install` o
`cargo binstall`, eseguire anche `cargo uninstall bomscan`.

`bomscan db update` scrive il database locale delle vulnerabilità in
`~/.bomscan/vuln.db`. Eliminare il clone non rimuove questo file.

> **AVVISO:** Il comando seguente elimina il database locale delle
> vulnerabilità. Le analisi offline non sono possibili finché non si esegue di
> nuovo `bomscan db update` o `bomscan db import`.

```bash
rm -r ~/.bomscan
```

## Riferimenti

- [Install Rust](https://www.rust-lang.org/tools/install): la guida ufficiale
  all'installazione di Rust e Cargo.
- [cargo build](https://doc.rust-lang.org/cargo/commands/cargo-build.html): il
  riferimento del comando Cargo per la fase di compilazione.
- [Documentazione di Git](https://git-scm.com/doc): il riferimento per
  `git clone`.
- [Specifica SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/): il formato dello
  SBOM di esempio.
- [API di OSV.dev](https://google.github.io/osv.dev/api/): l'API delle
  vulnerabilità interrogata dall'analisi.
- [NVD CVE API 2.0](https://nvd.nist.gov/developers/vulnerabilities): l'API di
  NVD interrogata dall'analisi.
- [Richiesta di chiave API NVD](https://nvd.nist.gov/developers/request-an-api-key):
  dove ottenere una chiave per `BOMSCAN_NVD_API_KEY`.
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog):
  il catalogo scaricato dall'analisi.
- [README.md](README.md), [REFERENCE.md](REFERENCE.md),
  [Guida per l'utente](documentation/User_Guide.md),
  [Guida per l'amministratore](documentation/Administrator_Guide.md) e
  [Guida alla risoluzione dei problemi](documentation/Troubleshooting_Guide.md):
  i documenti bomscan correlati.
