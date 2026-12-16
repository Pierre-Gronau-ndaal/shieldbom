# Guida utente di ShieldBOM

[English](User_Guide.md) | [Deutsch](User_Guide.de.md) |
[Français](User_Guide.fr.md) | [Español](User_Guide.es.md) | Italiano

Questa guida mostra come analizzare una SBOM con il comando `shieldbom` e come
leggere i risultati. Mostra inoltre come fermare una pipeline CI con il codice
di uscita e come inviare le analisi a un `shieldbom-server`. La guida si applica
a ShieldBOM 0.3.5.

Ogni opzione, valore predefinito e campo dell'API è descritto nel
[riferimento](../REFERENCE.md). Per installare e gestire il server, consultare
la [guida dell'amministratore](Administrator_Guide.it.md). Per trovare la causa
di un guasto, consultare la
[guida alla risoluzione dei problemi](Troubleshooting_Guide.it.md).

## Che cosa controlla ShieldBOM

ShieldBOM legge una distinta base del software (SBOM) ed esegue due controlli su
ogni componente:

- **Vulnerabilità.** ShieldBOM confronta il nome, la versione, l'URL del
  pacchetto (PURL) e il CPE del componente con i dati pubblici sulle
  vulnerabilità.
- **Licenze.** ShieldBOM rileva le licenze copyleft, le licenze mancanti e gli
  identificativi di licenza che non conosce.

ShieldBOM non modifica il file SBOM. I risultati vanno sullo standard output. I
messaggi di avanzamento, gli avvisi e le note vanno sullo standard error.

### Formati SBOM supportati

| Formato   | Versioni            | Estensioni dei file rilevate |
| --------- | ------------------- | ---------------------------- |
| SPDX      | 2.3 (JSON)          | `.spdx.json`                 |
| SPDX      | 2.3 (tag-value)     | `.spdx`, `.spdx.tv`          |
| CycloneDX | da 1.4 a 1.7 (JSON) | `.cdx.json`, `.bom.json`     |
| CycloneDX | da 1.4 a 1.7 (XML)  | `.cdx.xml`, `.bom.xml`       |

Se il nome del file ha un'altra estensione, ShieldBOM esamina il contenuto. Un
file JSON con `spdxVersion` è SPDX. Un file JSON con `bomFormat` è CycloneDX. Un
file che inizia con `SPDXVersion:` è SPDX tag-value. Un file XML che contiene
`cyclonedx` è CycloneDX XML.

ShieldBOM accetta file fino a 50 MiB e fino a 100.000 componenti. I campi
CycloneDX che ShieldBOM legge sono descritti nel [README](../README.md).

### Fonti delle vulnerabilità

| Fonte    | Quando ShieldBOM la usa                                                     |
| -------- | --------------------------------------------------------------------------- |
| OSV.dev  | Per ogni componente con un tipo di PURL coperto da OSV.dev                  |
| NVD      | Per i componenti senza tale PURL, e per tutti con `--nvd`                   |
| CISA KEV | Per ogni analisi online, per contrassegnare le vulnerabilità sfruttate note |

Un'analisi online richiede una connessione di rete verso questi servizi.
Un'analisi offline usa solo una copia locale dei dati sulle vulnerabilità.
L'analisi offline non usa il catalogo CISA KEV.

## Prerequisiti

- Un comando `shieldbom` installato. Il [README](../README.md) descrive la
  procedura di installazione.
- Un file SBOM in uno dei formati supportati.
- Per un'analisi online: una connessione di rete verso OSV.dev, la NVD e il
  catalogo CISA KEV.

## Verificare la versione installata

1. Mostrare la versione:

   ```bash
   shieldbom version
   ```

   L'output è simile a:

   ```text
   shieldbom 0.3.5
   ```

## Convalidare un file SBOM

Convalidare un file prima di analizzarlo. La convalida legge il file e conta i
componenti. Non cerca vulnerabilità.

1. Convalidare il file di esempio SPDX:

   ```bash
   shieldbom validate examples/smart-gateway-firmware.spdx.json
   ```

   L'output è:

   ```text
   Valid SPDX 2.3 (JSON) with 9 components
   ```

2. Se l'output inizia con `Validation failed:`, il formato non è supportato o il
   file non è corretto. Correggere il file SBOM. Quindi ripetere il passo 1.

Il codice di uscita è 0 per un file valido e 2 per un file non valido.

## Analizzare i file SBOM di esempio

La directory `examples/` contiene un prodotto firmware in due formati. Il
[README degli esempi](../examples/README.md) descrive i componenti.

1. Analizzare l'esempio SPDX:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json
   ```

2. Analizzare l'esempio CycloneDX:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json
   ```

3. Leggere la tabella nell'output. La sezione «Leggere i risultati dell'analisi»
   di questa guida spiega la tabella.

Gli esempi contengono un componente BusyBox con la licenza `GPL-2.0-only`.
Perciò ogni analisi degli esempi mostra un problema di licenza. Un'analisi
completa degli esempi restituisce il codice di uscita 1.

## Analizzare il proprio file SBOM

1. Analizzare il file:

   ```bash
   shieldbom scan your-product.spdx.json
   ```

2. Leggere le righe sullo standard error. La prima riga indica il numero di
   componenti e il formato rilevato:

   ```text
   Parsed 9 components from "your-product.spdx.json" (SPDX 2.3 (JSON))
   ```

3. Leggere i risultati sullo standard output.

4. Verificare il codice di uscita:

   ```bash
   echo $?
   ```

Per interrogare la NVD per tutti i componenti, aggiungere `--nvd`. La NVD limita
la frequenza delle richieste. Perciò un'analisi con `--nvd` è più lenta. Per
ottenere un limite più alto, impostare una chiave API della NVD nella variabile
d'ambiente `SHIELDBOM_NVD_API_KEY` prima dell'analisi.

## Scegliere un formato di output

Usare `--format` (forma breve `-f`) per scegliere il formato dei risultati. Il
formato predefinito è `table`.

| Formato | Contenuto                                 | Uso                         |
| ------- | ----------------------------------------- | --------------------------- |
| `table` | Tabella di testo per un terminale         | Revisione manuale           |
| `json`  | Il report di analisi completo in JSON     | Script, invio al server     |
| `sarif` | SARIF 2.1.0                               | Strumenti di code scanning  |
| `html`  | Report HTML                               | Revisione in un browser web |
| `cra`   | Report HTML per l'EU Cyber Resilience Act | Documentazione tecnica      |

Tutti i formati scrivono sullo standard output. Per conservare un report,
reindirizzare lo standard output su un file.

1. Scrivere un report JSON:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format json > report.json
   ```

2. Scrivere un report HTML:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format html > report.html
   ```

3. Aprire `report.html` in un browser web.

### Creare un report CRA

Il formato `cra` richiede l'identificazione del prodotto e del fabbricante.

1. Scrivere il report CRA con i dati del prodotto:

   ```bash
   shieldbom scan sbom.spdx.json --format cra --product-name "Smart Gateway" --product-version "2.4.1" --manufacturer "Example Manufacturer" --support-period "5 years from 2026-01-01" --update-mechanism "Signed OTA over HTTPS" > cra-report.html
   ```

2. Leggere lo standard error. Se manca un valore, ShieldBOM mostra questo
   avviso:

   ```text
   Warning: incomplete product identification (--product-name, --product-version, --manufacturer missing). The CRA report will contain placeholders and is marked as not suitable for compliance use.
   ```

3. Se compare l'avviso, aggiungere le opzioni mancanti. Quindi ripetere il passo
   1\.

> **AVVISO:** Il report CRA non certifica la conformità all'EU Cyber Resilience
> Act. Le decisioni di conformità sono responsabilità dell'utente.

### Scrivere un badge di stato

1. Aggiungere `--badge` e un percorso per il file SVG:

   ```bash
   shieldbom scan sbom.cdx.json --badge shieldbom-badge.svg
   ```

2. Copiare lo snippet per il README che ShieldBOM scrive sullo standard error.

## Leggere i risultati dell'analisi

Il formato `table` ha queste parti:

- Un'intestazione con il file, il formato rilevato e il numero di componenti.
- Una riga di riepilogo con il numero di rilevamenti critici, alti, medi e
  bassi.
- La sezione `Vulnerabilities`. Ogni riga mostra la gravità, l'ID della
  vulnerabilità, il componente e la versione. Le righe successive mostrano una
  breve descrizione e, se disponibili, i dati della tabella seguente.
- La sezione `License Issues`. Ogni riga mostra il tipo di problema, il
  componente, la versione e una descrizione.
- La riga `No issues found.` se l'analisi è completa e non ha rilevamenti.

ShieldBOM scrive una clausola di esclusione di responsabilità sullo standard
error dopo la tabella.

| Riga sotto un rilevamento | Significato                                                             |
| ------------------------- | ----------------------------------------------------------------------- |
| `Fix: upgrade to`         | La prima versione che corregge la vulnerabilità                         |
| `CISA KEV`                | La vulnerabilità è nel catalogo CISA delle vulnerabilità sfruttate note |
| `Unconfirmed:`            | I dati della NVD non confermano che questa versione sia interessata     |

Esempio di problema di licenza tratto dai file di esempio:

```text
  [Copyleft] busybox @ 1.36.0 - Copyleft license 'GPL-2.0-only' detected - may conflict with proprietary distribution
```

### Livelli di gravità

ShieldBOM usa questi livelli di gravità: `CRITICAL`, `HIGH`, `MEDIUM`, `LOW`,
`NONE` e `UNKNOWN`. Un rilevamento ha il livello `UNKNOWN` se la fonte non
indica alcuna gravità. La riga di riepilogo non conta i rilevamenti `UNKNOWN`.

### Avvisi e note sullo standard error

Leggere lo standard error dopo ogni analisi. Questi messaggi indicano che un
risultato non è completo:

| Il messaggio inizia con        | Significato                                                             |
| ------------------------------ | ----------------------------------------------------------------------- |
| `Warning: SCAN INCOMPLETE`     | Una o più ricerche non sono riuscite. Il codice di uscita è 2.          |
| `Note: ... Debian/Ubuntu`      | Alcuni pacchetti Debian o Ubuntu non hanno dati sul pacchetto sorgente. |
| `Note: offline scan.`          | Sono stati usati solo i dati locali. CISA KEV non è stato controllato.  |
| `Warning: No components found` | La SBOM non ha componenti. Il codice di uscita è 2.                     |

Un risultato senza rilevamenti non dimostra che un componente non abbia
vulnerabilità.

## Problemi di licenza

ShieldBOM segnala tre tipi di problemi di licenza:

| Tipo in JSON       | Tipo nella tabella | Causa                                             |
| ------------------ | ------------------ | ------------------------------------------------- |
| `CopyleftDetected` | `Copyleft`         | Una licenza copyleft, ad esempio `GPL-2.0-only`   |
| `MissingLicense`   | `Missing License`  | Il componente non ha alcuna licenza               |
| `UnknownLicense`   | `Unknown License`  | ShieldBOM non conosce l'identificativo di licenza |

ShieldBOM ignora gli identificativi `LicenseRef-`, `NOASSERTION` e `NONE`. Una
licenza copyleft non è un errore. Può entrare in conflitto con la distribuzione
di software proprietario. Esaminare ogni rilevamento copyleft con l'ufficio
legale.

Ogni problema di licenza imposta il codice di uscita a 1. L'opzione `--severity`
non modifica questo comportamento.

## Analizzare senza connessione di rete

Un'analisi offline usa un database locale delle vulnerabilità in
`~/.shieldbom/vuln.db`. Il comando `db update` riempie questo database da
OSV.dev per un elenco fisso di pacchetti. Perciò un'analisi offline trova meno
vulnerabilità di un'analisi online.

### Preparare il database locale

Eseguire questi passi su un computer con connessione di rete.

1. Scaricare i dati sulle vulnerabilità:

   ```bash
   shieldbom db update
   ```

2. Mostrare lo stato del database:

   ```bash
   shieldbom db info
   ```

3. Verificare che la riga `Last updated:` mostri la data corrente.

### Trasferire il database su un computer senza connessione di rete

1. Sul computer connesso, esportare il database:

   ```bash
   shieldbom db export vuln-db.sqlite
   ```

2. Copiare `vuln-db.sqlite` sul computer senza connessione di rete.

3. Su quel computer, importare il file:

   > **AVVISO:** L'importazione sostituisce il database locale in
   > `~/.shieldbom/vuln.db`. Se occorre conservare il database attuale,
   > esportarlo prima.

   ```bash
   shieldbom db import vuln-db.sqlite
   ```

4. Verificare che l'output mostri `Database imported successfully.`

### Eseguire un'analisi offline

1. Analizzare il file in modalità offline:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json --offline
   ```

2. Leggere gli avvisi sull'età del database:

   | Età del database | Risultato                                                |
   | ---------------- | -------------------------------------------------------- |
   | Meno di 7 giorni | Nessun messaggio                                         |
   | Da 7 a 29 giorni | Un avviso. L'analisi continua.                           |
   | 30 giorni o più  | Un errore. L'analisi si ferma con il codice di uscita 2. |

3. Se il database ha 30 giorni o più, aggiornarlo. Se non è possibile
   aggiornarlo, aggiungere `--allow-stale` al comando.

Se il database locale non esiste, l'analisi offline si ferma con questo
messaggio:

```text
Error: Database error: Local vulnerability database not found at /home/user/.shieldbom/vuln.db. Run 'shieldbom db update' first.
```

## Usare il codice di uscita in una pipeline CI

Il comando `scan` restituisce uno di questi codici di uscita:

| Codice di uscita | Significato                                                                           |
| ---------------- | ------------------------------------------------------------------------------------- |
| 0                | L'analisi è completa. Nessun rilevamento raggiunge o supera la soglia.                |
| 1                | Una vulnerabilità raggiunge o supera la soglia, oppure esiste un problema di licenza. |
| 2                | L'input non è valido, oppure l'analisi non è completa.                                |

Il codice di uscita 2 ha la precedenza sul codice di uscita 1. Un'analisi
incompleta restituisce il codice di uscita 2, anche se ha trovato vulnerabilità.

Anche alcuni altri errori restituiscono il codice di uscita 1. Ad esempio, un
database locale mancante in modalità offline e un invio non riuscito con
`--sync`. La causa è indicata sullo standard error.

### Impostare la soglia di gravità

L'opzione `--severity` imposta la soglia per il codice di uscita. I valori sono
`critical`, `high`, `medium`, `low` e `none`. Il valore predefinito è `medium`.

La soglia non filtra il report. Il report mostra sempre tutti i rilevamenti. Un
rilevamento con il livello `UNKNOWN` raggiunge o supera sempre la soglia.

1. Fermare la pipeline solo per i rilevamenti alti e critici:

   ```bash
   shieldbom scan sbom.cdx.json --severity high
   ```

### Aggiungere ShieldBOM a una pipeline CI

Il comando `init` scrive una configurazione CI e un file `shieldbom.toml` nella
directory corrente.

1. Andare nella directory radice del progetto.

2. Creare il workflow di GitHub Actions:

   ```bash
   shieldbom init --ci github
   ```

   Il comando scrive `.github/workflows/shieldbom.yml` e `shieldbom.toml`.

3. Per GitLab CI, usare invece `--ci gitlab`. Il comando scrive
   `gitlab-shieldbom.yml`. Copiare il job da questo file in `.gitlab-ci.yml`.

4. Aprire il file del workflow. Sostituire `sbom.cdx.json` con il percorso della
   SBOM del progetto.

5. Eseguire il commit dei file e il push.

Se un file esiste, `init` si ferma con un errore. Per sostituire il file,
aggiungere `--force`.

> **AVVISO:** In ShieldBOM 0.3.5 il comando `scan` non legge `shieldbom.toml`.
> Indicare le opzioni sulla riga di comando.

## Usare l'API del server

Un `shieldbom-server` conserva i risultati delle analisi per ogni account. Il
server è in ascolto sulla porta 3000 e usa HTTP in chiaro. Negli esempi l'URL
del server è `http://localhost:3000`. Usare l'URL fornito dall'amministratore.

Tutti i corpi di richiesta e di risposta sono in JSON. Una risposta di errore ha
un solo campo, `error`, ad esempio `{"error":"invalid email"}`.

### Ottenere una chiave API

1. Registrare un account con il proprio indirizzo e-mail:

   ```bash
   curl -s -X POST http://localhost:3000/api/v1/auth/register -H 'Content-Type: application/json' -d '{"email":"user@example.com"}'
   ```

2. Leggere la risposta. La risposta è simile a:

   ```json
   {"account_id":"acc_a05d7e0f-a029-40c0-b416-f177fb735a83","email":"user@example.com","api_key":"sk_live_...","key_prefix":"sk_live_98273a9","plan":"free"}
   ```

3. Conservare il valore di `api_key` in un archivio di segreti.

   > **AVVISO:** Il server mostra la chiave API una sola volta. Il server
   > conserva solo un hash della chiave. Una chiave persa non si può recuperare.

4. Impostare la chiave nell'ambiente della shell:

   ```bash
   export SHIELDBOM_API_KEY='sk_live_...'
   ```

Ogni indirizzo e-mail si può registrare una sola volta. Una seconda
registrazione restituisce HTTP 400 con `email already registered`.

### Inviare un'analisi con il comando shieldbom

1. Impostare l'URL del server:

   ```bash
   export SHIELDBOM_SERVER_URL=http://localhost:3000
   ```

2. Analizzare il file e inviare il risultato:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json --sync
   ```

3. Verificare che lo standard error mostri una riga simile a:

   ```text
   Scan uploaded successfully (id: a7df5326-a05e-4ef7-9e93-b4be9263497e, components: 9, vulns: 24)
   ```

> **AVVISO:** Senza `SHIELDBOM_SERVER_URL` né `--server`, `--sync` invia il
> risultato a `https://api.shieldbom.com`.

### Inviare un'analisi con curl

1. Scrivere il risultato dell'analisi in JSON:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format json > report.json
   ```

2. Inviare il file al server:

   ```bash
   curl -s -X POST http://localhost:3000/api/v1/scans -H "Authorization: Bearer $SHIELDBOM_API_KEY" -H 'Content-Type: application/json' --data-binary @report.json
   ```

3. Leggere la risposta. Il campo `id` identifica l'analisi sul server.

### Elencare le proprie analisi

Il server mostra solo le analisi dell'account. L'analisi più recente compare per
prima.

1. Ottenere la prima pagina di analisi:

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" 'http://localhost:3000/api/v1/scans'
   ```

2. Ottenere la pagina successiva. Impostare `offset` sul numero di analisi già
   ottenute:

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" 'http://localhost:3000/api/v1/scans?limit=20&offset=20'
   ```

3. Ripetere il passo 2 con un `offset` maggiore finché la risposta non è `[]`.

| Parametro | Predefinito | Valori consentiti                                                       |
| --------- | ----------- | ----------------------------------------------------------------------- |
| `limit`   | 20          | Da 1 a 100. Un valore minore diventa 1. Un valore maggiore diventa 100. |
| `offset`  | 0           | 0 o più. Un valore negativo diventa 0.                                  |

Ogni elemento dell'elenco contiene i conteggi dell'analisi: `total_components`,
`total_vulns`, `critical_count`, `high_count`, `medium_count`, `low_count` e
`license_issues`.

### Ottenere un'analisi

1. Ottenere l'analisi tramite il suo ID:

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" http://localhost:3000/api/v1/scans/a7df5326-a05e-4ef7-9e93-b4be9263497e
   ```

2. Leggere il campo `report`. Questo campo contiene il report di analisi
   completo.

Se l'analisi non esiste nell'account, il server restituisce HTTP 404.

### Errori dell'API

| Stato HTTP | Valore di `error`              | Causa                                             |
| ---------- | ------------------------------ | ------------------------------------------------- |
| 400        | `invalid email`                | L'indirizzo e-mail è vuoto o non contiene `@`     |
| 400        | `email already registered`     | Esiste già un account per questo indirizzo e-mail |
| 401        | `missing Authorization header` | La richiesta non ha l'header `Authorization`      |
| 401        | `invalid Authorization format` | L'header non inizia con `Bearer`                  |
| 401        | `invalid or revoked API key`   | Il server non conosce la chiave API               |
| 404        | `scan <id> not found`          | L'ID dell'analisi non esiste nell'account         |

Se il corpo di `POST /api/v1/scans` non è un report JSON di ShieldBOM, il server
restituisce HTTP 422 con un messaggio in testo semplice.

## Documenti correlati

- [Riferimento](../REFERENCE.md): tutti i comandi, le opzioni, le variabili
  d'ambiente e i campi dell'API.
- [README](../README.md): installazione e panoramica del prodotto.
- [README degli esempi](../examples/README.md): i file SBOM di esempio.
- [Guida dell'amministratore](Administrator_Guide.it.md): installare e gestire
  `shieldbom-server`.
- [Guida alla risoluzione dei problemi](Troubleshooting_Guide.it.md): cause e
  correzioni dei guasti.

## Riferimenti

Specifiche e servizi:

- [Specifica SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/)
- [Panoramica della specifica CycloneDX](https://cyclonedx.org/specification/overview/)
- [Schema OSV](https://ossf.github.io/osv-schema/)
- [Documentazione dell'API di OSV.dev](https://google.github.io/osv.dev/api/)
- [API NVD Vulnerability 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Catalogo CISA Known Exploited Vulnerabilities](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: specifica di denominazione CPE 2.3](https://csrc.nist.gov/pubs/ir/7695/final)
- [Specifica Package URL (PURL)](https://github.com/package-url/purl-spec)
- [Specifica OASIS SARIF 2.1.0](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)
- [Regolamento (UE) 2024/2847, il Cyber Resilience Act](https://eur-lex.europa.eu/eli/reg/2024/2847/oj)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Strumenti:

- [Manuale di curl](https://curl.se/docs/manpage.html)

Documenti correlati in questo repository:

- [Riferimento di ShieldBOM: comandi, opzioni e API HTTP](../REFERENCE.md)
- [Guida dell'amministratore](Administrator_Guide.it.md)
- [Guida alla risoluzione dei problemi](Troubleshooting_Guide.it.md)
- [Guida per lo sviluppatore](Developer_Guide.it.md)
- [Documentazione di architettura arc42](arc42/en/)
