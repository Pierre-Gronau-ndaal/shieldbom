# Avvio rapido di ShieldBOM

Questa guida compila ShieldBOM dai sorgenti ed esegue una prima verifica e una
prima analisi dello SBOM di esempio incluso nel repository.

## Prerequisiti

- Git.
- Una toolchain Rust con Cargo. La CI usa la toolchain stabile attuale. Il
  workspace non dichiara una versione minima di Rust.
- Un compilatore C. SQLite (incluso) e il provider TLS `ring` compilano codice
  C.
- Accesso di rete a GitHub e crates.io per la compilazione.
- Accesso di rete a `api.osv.dev`, `services.nvd.nist.gov` e `www.cisa.gov` per
  un'analisi online.

Questi passaggi non richiedono diritti di amministratore.

## Installazione

1. Clonare il repository ed entrare nella directory:

   ```bash
   git clone https://github.com/Pierre-Gronau-ndaal/shieldbom.git
   cd shieldbom
   ```

2. Compilare il binario `shieldbom`:

   ```bash
   cargo build --release --locked -p shieldbom
   ```

   La compilazione scrive il binario in `target/release/shieldbom`.

## Verificare l'installazione

Mostrare la versione:

```bash
./target/release/shieldbom --version
```

Il comando stampa il nome e la versione, per esempio `shieldbom 0.3.5`.

## Primi passi

1. Verificare lo SBOM di esempio. Questo passaggio non usa la rete:

   ```bash
   ./target/release/shieldbom validate examples/smart-gateway-firmware.spdx.json
   ```

   Il comando stampa `Valid SPDX 2.3 (JSON) with 9 components`.

2. Analizzare lo SBOM di esempio. Questo passaggio usa la rete:

   ```bash
   ./target/release/shieldbom scan examples/smart-gateway-firmware.spdx.json
   ```

   Il comando mostra le vulnerabilità e i problemi di licenza in una tabella.
   L'esempio contiene componenti con vulnerabilità note, quindi il comando
   termina con il codice di uscita 1. Il codice di uscita 2 indica che una
   richiesta è fallita e che l'analisi è incompleta.

3. Scrivere il risultato in formato JSON in un file:

   ```bash
   ./target/release/shieldbom scan examples/smart-gateway-firmware.spdx.json --format json > scan.json
   ```

## Configurazione

Senza chiave API di NVD, ogni richiesta a NVD richiede circa 6,5 secondi per
componente. Per accelerarle, impostare la chiave prima dell'analisi:

```bash
export SHIELDBOM_NVD_API_KEY="<your-nvd-api-key>"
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

Per rimuovere il software, eliminare la directory clonata `shieldbom`.

`shieldbom db update` scrive il database locale delle vulnerabilità in
`~/.shieldbom/vuln.db`. Eliminare il clone non rimuove questo file.

> **AVVISO:** Il comando seguente elimina il database locale delle
> vulnerabilità. Le analisi offline non sono possibili finché non si esegue di
> nuovo `shieldbom db update` o `shieldbom db import`.

```bash
rm -r ~/.shieldbom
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
  dove ottenere una chiave per `SHIELDBOM_NVD_API_KEY`.
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog):
  il catalogo scaricato dall'analisi.
- [README.md](README.md), [REFERENCE.md](REFERENCE.md),
  [Guida per l'utente](documentation/User_Guide.md),
  [Guida per l'amministratore](documentation/Administrator_Guide.md) e
  [Guida alla risoluzione dei problemi](documentation/Troubleshooting_Guide.md):
  i documenti ShieldBOM correlati.
