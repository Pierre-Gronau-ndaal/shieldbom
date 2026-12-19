# Guida alla risoluzione dei problemi di bomscan

Questa guida aiuta a trovare e correggere i guasti di bomscan 0.3.9: lo
strumento da riga di comando `bomscan` e l'API HTTP `bomscan-server`. Ogni voce
indica il sintomo (il messaggio visibile), la causa e il rimedio. I messaggi
sono copiati dal codice sorgente.

Per i guasti dell'host (CPU, memoria, disco, rete, systemd, kernel), vedere le
sezioni alla fine di questa guida.

## Uso di questa guida

1. Annotare il codice di uscita del comando (vedere
   [Codici di uscita](#codici-di-uscita)).
2. Annotare il messaggio sullo standard error.
3. Cercare in questa guida l'inizio del messaggio.
4. Eseguire i passi del rimedio.
5. Eseguire di nuovo il comando e verificare che il messaggio non compaia più.

## Codici di uscita

`bomscan scan` usa questi codici di uscita:

| Codice | Significato                                                                                                                             |
| ------ | --------------------------------------------------------------------------------------------------------------------------------------- |
| 0      | L'analisi è completa. Nessuna vulnerabilità pari o superiore alla soglia `--severity` e nessun problema di licenza.                     |
| 1      | L'analisi è completa e ha trovato vulnerabilità pari o superiori alla soglia, o problemi di licenza. Vedere anche l'avviso.             |
| 2      | L'input non è valido, il database offline è troppo vecchio, oppure l'analisi è incompleta (una o più interrogazioni non sono riuscite). |

> **AVVISO:** Il codice di uscita 1 ha due significati. Secondo `--help`, gli
> errori danno il codice 2. Questo vale solo per gli errori di input, un
> database offline scaduto e le lacune dell'analisi. Gli altri errori terminano
> il programma con il codice 1, lo stesso codice di «risultati sopra la soglia».
> Esempi: `--sync` senza chiave API, un caricamento non riuscito e un database
> offline mancante. In una pipeline di CI, leggere lo standard error prima di
> concludere che il codice 1 indica dei risultati.

Questi errori danno il codice di uscita 1 e iniziano con `Error:`:

- Gli errori di `bomscan db update`, `db export` e `db import`.
- Un database offline mancante durante `bomscan scan --offline`.
- Tutti gli errori di `--sync`.
- Gli errori di `bomscan init`.
- Uno standard output che si chiude prima che il rapporto sia scritto, per
  esempio in `bomscan scan ... | head`: `Error: Broken pipe (os error 32)`.

`bomscan validate` dà il codice di uscita 2 e il messaggio `Validation failed:`
se il file non è uno SBOM valido.

## Raccogliere i dati di diagnostica

Eseguire questi passi prima di segnalare un problema.

1. Annotare la versione:

   ```bash
   bomscan version
   ```

2. Annotare lo stato del database offline:

   ```bash
   bomscan db info
   ```

3. Validare il file SBOM senza interrogazione delle vulnerabilità:

   ```bash
   bomscan validate sbom.cdx.json
   ```

4. Eseguire di nuovo l'analisi con i log di debug. Il filtro dei log è la
   variabile d'ambiente `RUST_LOG`:

   ```bash
   RUST_LOG=debug bomscan scan sbom.cdx.json
   ```

   Le righe di log vanno sullo standard output, insieme al rapporto. Usare il
   formato tabella predefinito per raccogliere i log. Non usare i log come
   rapporto JSON.

5. Annotare il codice di uscita:

   ```bash
   echo "$?"
   ```

## Errori del file di input

`bomscan scan` e `bomscan validate` leggono il file SBOM con lo stesso parser.
Gli errori di questa sezione danno il codice di uscita 2.

### Il file non è leggibile

**Sintomo:** `Error: Failed to read metadata: <path>: No such file or directory`
o `Error: Failed to read file: <path>: ...`.

**Causa:** Il percorso è errato, l'utente non può leggere il file, oppure il
file non è testo UTF-8 valido.

**Rimedio:**

1. Verificare che il percorso sia corretto.

2. Verificare che l'utente possa leggere il file:

   ```bash
   ls -l sbom.cdx.json
   ```

3. Verificare che il file sia testo UTF-8:

   ```bash
   file sbom.cdx.json
   ```

### Il file supera i 50 MiB

**Sintomo:** `Error: Input file too large: <n> bytes (max 50 MB)`.

**Causa:** bomscan non legge file più grandi di 50 MiB (52.428.800 byte). Questo
limite protegge il processo dall'esaurimento della memoria.

**Rimedio:**

1. Verificare che il file sia uno SBOM e non un archivio o un log.
2. Dividere lo SBOM in SBOM più piccoli, per esempio uno SBOM per immagine o per
   sottoprogetto.
3. Analizzare ogni SBOM più piccolo.

### Lo SBOM ha più di 100.000 componenti

**Sintomo:** `Error: Too many components: <n> (max 100,000)`.

**Causa:** bomscan non accetta uno SBOM con più di 100.000 componenti.

**Rimedio:** Dividere lo SBOM in SBOM più piccoli. Analizzare ogni SBOM più
piccolo.

### bomscan non rileva il formato

**Sintomo:**
`Error: Unsupported SBOM format: Could not detect format for: <path>`.

**Causa:** bomscan determina il formato prima dal nome del file, poi dal
contenuto:

| Il nome del file termina con | Formato        |
| ---------------------------- | -------------- |
| `.spdx.json`                 | SPDX JSON      |
| `.spdx`, `.spdx.tv`          | SPDX tag-value |
| `.cdx.json`, `.bom.json`     | CycloneDX JSON |
| `.cdx.xml`, `.bom.xml`       | CycloneDX XML  |

| Contenuto                                                   | Formato        |
| ----------------------------------------------------------- | -------------- |
| Oggetto JSON con la chiave `spdxVersion`                    | SPDX JSON      |
| Oggetto JSON con la chiave `bomFormat`                      | CycloneDX JSON |
| Testo che inizia con `SPDXVersion:`                         | SPDX tag-value |
| Testo che inizia con `<` e contiene `cyclonedx` (minuscolo) | CycloneDX XML  |

Se nessuna regola si applica, il formato è sconosciuto.

**Rimedio:**

1. Rinominare il file con una delle estensioni della prima tabella.
2. Se non è possibile rinominare il file, verificare che il contenuto rispetti
   una delle regole della seconda tabella.
3. Verificare che il file sia SPDX 2.3 o CycloneDX da 1.4 a 1.7. bomscan non
   legge altri formati.

### Il parser rifiuta il contenuto

**Sintomo:** Uno di questi messaggi:

- `Error: Failed to parse SBOM: SPDX JSON: <detail>`
- `Error: Failed to parse SBOM: CycloneDX JSON: <detail>`
- `Error: Failed to parse SBOM: CycloneDX XML: <detail>`

**Causa:** Il nome del file o il contenuto ha scelto un parser, ma il contenuto
non è valido per quel formato. Una causa frequente è un'estensione errata, per
esempio contenuto XML in un file chiamato `sbom.cdx.json`.

**Rimedio:**

1. Leggere `<detail>`. Indica la riga, la colonna o il campo errato.
2. Verificare che l'estensione corrisponda al contenuto.
3. Generare di nuovo lo SBOM con il generatore di SBOM.
4. Eseguire `bomscan validate <file>` per verificare che il file sia corretto.

### Il file XML contiene una dichiarazione DOCTYPE o ENTITY

**Sintomo:**

```text
Error: Failed to parse SBOM: XML DOCTYPE/ENTITY declarations are not allowed for security reasons
```

**Causa:** Il file CycloneDX XML contiene il testo `<!DOCTYPE` o `<!ENTITY`
(maiuscolo o minuscolo, in qualsiasi posizione, anche in un commento). bomscan
rifiuta queste dichiarazioni per impedire attacchi di entità esterna XML (XXE) e
di espansione delle entità.

**Rimedio:**

1. Trovare la dichiarazione:

   ```bash
   grep -n -i -e '<!DOCTYPE' -e '<!ENTITY' sbom.cdx.xml
   ```

2. Verificare che il file provenga da una fonte attendibile.

3. Generare di nuovo lo SBOM senza dichiarazione del tipo di documento, oppure
   usare CycloneDX JSON.

> **AVVISO:** Non rimuovere la dichiarazione da uno SBOM non attendibile. Una
> dichiarazione di entità inattesa può essere un attacco. Accertare prima
> l'origine del file.

### Lo SBOM non contiene componenti

**Sintomo:**
`Warning: No components found in SBOM file. The file may be malformed or empty.`
Il codice di uscita è 2.

**Causa:** Il parser ha letto il file senza errori, ma non ha trovato alcun
componente. Esempi: un file CycloneDX senza l'array `components`, o un file SPDX
senza pacchetti. Per uno SBOM vuoto bomscan non interroga le vulnerabilità.

**Rimedio:**

1. Verificare che il generatore di SBOM abbia trovato le dipendenze del
   progetto.
2. Verificare che i componenti siano nell'array `components` di primo livello
   (CycloneDX) o in `packages` (SPDX).
3. Generare di nuovo lo SBOM.

## Errori dell'interrogazione delle vulnerabilità

Un'analisi online invia interrogazioni a questi servizi:

| Servizio | Usato per                                                                                           |
| -------- | --------------------------------------------------------------------------------------------------- |
| OSV.dev  | Componenti con un URL di pacchetto (PURL) di un tipo coperto da OSV.dev                             |
| NVD      | Componenti senza PURL, con un tipo di PURL non coperto da OSV.dev, o tutti i componenti con `--nvd` |
| CISA KEV | Il catalogo delle vulnerabilità sfruttate note, per i risultati                                     |

Un'interrogazione non riuscita non interrompe l'analisi. bomscan la registra
come lacuna dell'analisi.

### L'analisi è incompleta (codice di uscita 2)

**Sintomo:**

```text
Warning: SCAN INCOMPLETE - <n> vulnerability lookup(s) failed or were not possible. The result is NOT evidence of absence of vulnerabilities (exit code 2).
  - <component> @ <version> [<source>]: <reason>
```

bomscan mostra le prime 10 lacune e poi `... and <n> more`.

**Causa:** Una o più interrogazioni non hanno dato un risultato. Il rapporto è
incompleto. bomscan dà il codice di uscita 2 anche in presenza di risultati,
perché il risultato non è affidabile.

**Rimedio:** Cercare il `<reason>` in questa tabella e applicare il rimedio
corrispondente.

| Motivo                                                                 | Rimedio                                                                                             |
| ---------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| `no version in SBOM; not queried`                                      | Aggiungere la versione del componente nello SBOM.                                                   |
| `not queried: OSV.dev unreachable or not responding`                   | Vedere [OSV.dev o NVD non è raggiungibile](#osvdev-o-nvd-non-%C3%A8-raggiungibile).                 |
| `not queried: NVD unreachable or not responding`                       | Vedere [OSV.dev o NVD non è raggiungibile](#osvdev-o-nvd-non-%C3%A8-raggiungibile).                 |
| `request timed out`, `could not connect`, `request failed`             | Vedere [OSV.dev o NVD non è raggiungibile](#osvdev-o-nvd-non-%C3%A8-raggiungibile).                 |
| `unreadable response`                                                  | Ripetere l'analisi più tardi. Il servizio ha inviato una risposta che bomscan non riesce a leggere. |
| `HTTP <code>` (other status)                                           | Ripetere l'analisi più tardi. Il servizio ha inviato uno stato di errore.                           |
| `rate limited (HTTP 429); set BOMSCAN_NVD_API_KEY or retry later`      | Vedere [NVD è lento o limita la frequenza](#nvd-%C3%A8-lento-o-limita-la-frequenza).                |
| `HTTP 403; check BOMSCAN_NVD_API_KEY or retry later`                   | Vedere [NVD è lento o limita la frequenza](#nvd-%C3%A8-lento-o-limita-la-frequenza).                |
| `results truncated ...`                                                | Vedere [I risultati sono troncati](#i-risultati-sono-troncati).                                     |
| `catalogue unavailable; known-exploited status not checked` (CISA KEV) | Vedere [Il catalogo CISA KEV non è disponibile](#il-catalogo-cisa-kev-non-%C3%A8-disponibile).      |

> **AVVISO:** Non accettare un'analisi con codice di uscita 2 come risultato
> pulito. L'assenza di un risultato non dimostra che il componente non abbia
> vulnerabilità.

### OSV.dev o NVD non è raggiungibile

**Sintomo:** Lacune dell'analisi con il motivo `could not connect`,
`request timed out` o `request failed`, seguite da lacune con il motivo
`not queried: OSV.dev unreachable or not responding` o
`not queried: NVD unreachable or not responding`. Il codice di uscita è 2.

**Causa:** L'host non riesce ad aprire una connessione HTTPS verso `api.osv.dev`
o `services.nvd.nist.gov`. Dopo 3 errori consecutivi perché un host non è
raggiungibile, bomscan smette di interrogare quel servizio. Registra i
componenti rimanenti come lacune. In questo modo un job di CI non attende molti
timeout.

**Rimedio:**

1. Verificare che l'host possa risolvere e raggiungere i servizi:

   ```bash
   curl -sS -o /dev/null -w '%{http_code}\n' https://api.osv.dev/v1/query \
     -H 'Content-Type: application/json' -d '{}'
   curl -sS -o /dev/null -w '%{http_code}\n' \
     'https://services.nvd.nist.gov/rest/json/cves/2.0?resultsPerPage=1'
   ```

   Qualsiasi codice di stato HTTP indica che la connessione funziona. `000`
   indica che la connessione non è riuscita.

2. Verificare che il firewall consenta la porta TCP 443 in uscita verso questi
   host.

3. Verificare la risoluzione DNS e il percorso di rete. Vedere
   [Diagnostica Linux a livello di host](#diagnostica-linux-a-livello-di-host).

4. Se l'host non ha accesso a Internet, usare un'analisi offline. Vedere
   [Errori del database offline](#errori-del-database-offline).

### TLS non riesce dietro un proxy di ispezione

**Sintomo:** Tutte le interrogazioni online non riescono con `request failed` o
`could not connect`, ma `curl` verso lo stesso URL funziona sullo stesso host.

**Causa:** bomscan considera attendibili solo i certificati radice Mozilla
integrati nel binario. Non usa l'archivio dei certificati del sistema operativo.
Un dispositivo di rete che ispeziona TLS e firma i certificati con un'autorità
di certificazione privata non è attendibile. Non è possibile aggiungere
un'autorità di certificazione a bomscan.

**Rimedio:**

1. Chiedere all'amministratore di rete di escludere `api.osv.dev`,
   `services.nvd.nist.gov` e `www.cisa.gov` dall'ispezione TLS.
2. Se non è possibile, eseguire l'analisi su un host con accesso diretto a
   Internet, oppure usare un'analisi offline.

### NVD è lento o limita la frequenza

**Sintomo:** L'analisi dura a lungo quando molti componenti vanno a NVD. Oppure
le lacune dell'analisi hanno il motivo
`rate limited (HTTP 429); set BOMSCAN_NVD_API_KEY or retry later` o
`HTTP 403; check BOMSCAN_NVD_API_KEY or retry later`.

**Causa:** NVD limita la frequenza delle richieste. bomscan invia una richiesta
alla volta:

| Condizione                        | Pausa tra le richieste |
| --------------------------------- | ---------------------- |
| Nessuna chiave API di NVD         | 6,5 s                  |
| `BOMSCAN_NVD_API_KEY` è impostata | 0,65 s                 |

bomscan prova ogni pagina fino a 3 volte dopo un HTTP 429, un errore del server
(5xx) o un timeout. Un HTTP 403 indica di solito una chiave API che NVD non
accetta. Se la chiave è vuota o contiene caratteri non validi in un'intestazione
HTTP, bomscan mostra questo messaggio:

```text
Warning: BOMSCAN_NVD_API_KEY is empty or contains invalid characters; querying NVD without an API key.
```

**Rimedio:**

1. Richiedere una chiave API a NVD.

2. Impostare la chiave nell'ambiente dell'analisi:

   ```bash
   export BOMSCAN_NVD_API_KEY='<your-key>'
   ```

3. Verificare che la chiave non contenga spazi né interruzioni di riga.

4. Aggiungere un PURL a ogni componente che ne ha uno. I componenti con un PURL
   di un tipo coperto da OSV.dev vanno a OSV.dev, non a NVD.

5. Usare `--nvd` solo quando occorre interrogare NVD per tutti i componenti.

> **AVVISO:** Mantenere segreta la chiave API di NVD. Non scriverla in un file
> di CI, in uno script o in un log. Usare l'archivio dei segreti del sistema di
> CI.

### I risultati sono troncati

**Sintomo:** Una lacuna dell'analisi con uno di questi motivi:

```text
results truncated (more than 10 result pages)
results truncated (<n> of <total> CVEs read); add a CPE to this SBOM entry to narrow the lookup
```

Il primo motivo proviene da OSV.dev, il secondo da NVD.

**Causa:** L'interrogazione ha dato più risultati di quanti bomscan ne legga per
un componente. Con NVD succede soprattutto con una ricerca per parola chiave: un
componente senza CPE viene cercato per nome, e un nome comune corrisponde a
molte CVE. bomscan conserva i risultati letti, ma registra il componente come
lacuna.

**Rimedio:**

1. Aggiungere un CPE al componente nello SBOM (campo `cpe` in CycloneDX,
   riferimento esterno in SPDX).
2. Aggiungere un PURL al componente, se ne ha uno.
3. Eseguire di nuovo l'analisi.

### Il catalogo CISA KEV non è disponibile

**Sintomo:** Una lacuna dell'analisi
`[CISA KEV]: catalogue unavailable; known-exploited status not checked`.

**Causa:** bomscan non è riuscito a scaricare o leggere il catalogo CISA delle
vulnerabilità sfruttate note da `www.cisa.gov`. Senza il catalogo, il rapporto
non può indicare quali risultati sono noti come sfruttati. bomscan registra
questa lacuna solo se l'analisi ha dei risultati.

**Rimedio:**

1. Verificare che l'host possa raggiungere il catalogo:

   ```bash
   curl -sS -o /dev/null -w '%{http_code}\n' \
     https://www.cisa.gov/sites/default/files/feeds/known_exploited_vulnerabilities.json
   ```

2. Se il risultato non è `200`, ripetere l'analisi più tardi.

### I componenti Debian o Ubuntu non sono verificati

**Sintomo:**

```text
Note: <n> Debian/Ubuntu component(s) have no source package information (no usable `upstream` qualifier) and no findings. ...
```

Il codice di uscita non cambia.

**Causa:** OSV.dev registra le vulnerabilità di Debian e Ubuntu con il nome del
pacchetto sorgente. Il PURL del componente indica solo il nome del pacchetto
binario e non ha il qualificatore `upstream`. Per un nome che non conosce,
OSV.dev può rispondere «nessuna vulnerabilità».

**Rimedio:** Generare lo SBOM con un generatore che scriva il qualificatore
`upstream` nei PURL di Debian e Ubuntu, per esempio
`pkg:deb/debian/libssl3@3.0.11-1~deb12u2?upstream=openssl`.

## Errori del database offline

`bomscan scan --offline` usa il database SQLite locale `~/.bomscan/vuln.db`. La
directory deriva dalla variabile d'ambiente `HOME`. Per leggere un altro file di
database, passarlo con `--db`, ad esempio
`bomscan scan --offline --db /srv/bomscan/vuln.db sbom.json`. I controlli
seguenti si applicano allora a quel file. `--db` senza `--offline` è un errore
di utilizzo (codice di uscita 2).

### Il database non esiste

**Sintomo:**

```text
Error: Database error: Local vulnerability database not found at <path>. Run 'bomscan db update' first.
```

Il codice di uscita è 1.

**Causa:** Il file `~/.bomscan/vuln.db` non esiste per l'utente che esegue
l'analisi. Un runner di CI o un account di servizio ha spesso una `HOME` diversa
da quella dell'account che ha creato il database.

**Rimedio:**

1. Mostrare la posizione prevista:

   ```bash
   bomscan db info
   ```

2. Eseguire uno di questi passi:

   - Su un host con accesso a Internet, eseguire `bomscan db update`.
   - Su un host senza accesso a Internet, importare un database esportato
     (vedere [L'importazione rifiuta il file](#limportazione-rifiuta-il-file)).

3. Eseguire l'analisi con lo stesso utente e la stessa `HOME`.

### Il database è troppo vecchio

**Sintomo:**

```text
Error: Vulnerability database is <n> days old (last updated >30 days ago).
Run 'bomscan db update' to refresh, or pass --allow-stale to override.
```

Il codice di uscita è 2.

Tra 7 e 29 giorni, bomscan mostra solo
`Warning: Vulnerability database is <n> days old. Run 'bomscan db update' to refresh.`

**Causa:** Il valore `last_updated` del database risale a 30 o più giorni fa. Un
database vecchio non contiene le nuove vulnerabilità.

**Rimedio:**

1. Aggiornare il database:

   ```bash
   bomscan db update
   ```

2. Su un host isolato, importare una nuova esportazione.

3. Usare `--allow-stale` solo se si accetta che le nuove vulnerabilità manchino
   dal risultato. Documentare questa decisione.

### L'aggiornamento è incompleto

**Sintomo:** `bomscan db update` mostra righe come `FAILED: request timed out`,
`FAILED: HTTP <code>` o `FAILED: results truncated (more than 10 result pages)`,
poi `Warning: UPDATE INCOMPLETE` con l'elenco dei pacchetti non riusciti, e
termina con il codice di uscita 2.

**Causa:** Almeno un pacchetto iniziale non è stato scaricato fino all'ultima
pagina dei risultati. bomscan conserva gli avvisi letti, ma non modifica
`last_updated`: `bomscan db info` mostra la data precedente in `Last updated` e
i pacchetti non riusciti in `Seed packages`. Una rete lenta può causare timeout:
ogni richiesta ha 30 secondi.

**Rimedio:**

1. Leggere l'elenco dei pacchetti non riusciti.
2. Se un motivo è `could not connect`, `request timed out` o `HTTP`, correggere
   il problema di rete (vedere
   [OSV.dev o NVD non è raggiungibile](#osvdev-o-nvd-non-%C3%A8-raggiungibile)).
3. Eseguire di nuovo `bomscan db update`.
4. Verificare che `bomscan db info` mostri `(complete)` dopo `Last attempt`.

> **AVVISO:** Il database offline copre meno di un'analisi online. I componenti
> che non sono nel database non danno risultati. Un risultato offline pulito non
> è un'analisi completa.

### La directory home è sconosciuta

**Sintomo:** `Error: Could not determine home directory (HOME not set)`. Il
codice di uscita è 1.

**Causa:** La variabile d'ambiente `HOME` non è impostata. Succede in alcune
immagini di container, servizi systemd e job di cron.

**Rimedio:** Impostare `HOME` su una directory in cui l'utente può scrivere:

```bash
export HOME=/var/lib/bomscan
bomscan db info
```

### La directory del database non può essere creata

**Sintomo:** `Error: Failed to create DB directory: <path>: Permission denied` o
`Error: Database error: Failed to open DB: <detail>`.

**Causa:** L'utente non può scrivere in `$HOME`, oppure `~/.bomscan/vuln.db`
appartiene a un altro utente.

**Rimedio:**

1. Verificare il proprietario e i permessi:

   ```bash
   ls -ld "$HOME" "$HOME/.bomscan" "$HOME/.bomscan/vuln.db"
   ```

2. Assegnare la directory e il file all'utente che esegue bomscan, oppure
   impostare `HOME` su una directory che appartiene a quell'utente.

### L'esportazione non riesce

**Sintomo:** Uno di questi messaggi:

```text
Error: Local vulnerability database not found at <path>.
Run 'bomscan db update' first to download vulnerability data.
Error: Failed to copy database from <source> to <target>
```

**Causa:** Non esiste un database locale, oppure il percorso di destinazione non
è scrivibile.

**Rimedio:**

1. Eseguire `bomscan db update`.

2. Verificare che la directory di destinazione esista e che l'utente possa
   scriverci.

3. Eseguire di nuovo l'esportazione:

   ```bash
   bomscan db export bomscan-vuln.db
   ```

### L'importazione rifiuta il file

**Sintomo:** Uno di questi messaggi. Il codice di uscita è 1.

- `Error: Import file not found: <path>`
- `Error: Database error: File is not a valid SQLite database: <detail>`
- `Error: Database error: Failed to query database schema: <detail>`
- `Error: Invalid bomscan database: missing 'vulnerabilities' table.`
- `Error: Invalid bomscan database: missing 'metadata' table.`
- `Error: Database error: Invalid bomscan database: 'vulnerabilities'`
  `table has unexpected schema: <detail>`

**Causa:** Il file non è un database creato da `bomscan db export`, oppure il
file si è danneggiato durante il trasferimento.

**Rimedio:**

1. Verificare che il file sia stato creato con `bomscan db export`.

2. Confrontare un checksum del file sull'host di origine e su quello di
   destinazione:

   ```bash
   sha256sum bomscan-vuln.db
   ```

3. Se i checksum non coincidono, trasferire di nuovo il file.

4. Importare il file:

   ```bash
   bomscan db import bomscan-vuln.db
   ```

> **AVVISO:** L'importazione sostituisce `~/.bomscan/vuln.db`. Esportare prima
> il database attuale se occorre conservarlo.

## Errori del caricamento (`--sync`)

`bomscan scan --sync` invia il rapporto a `POST /api/v1/scans` sul server
indicato da `--server` o `BOMSCAN_SERVER_URL`. Tutti gli errori di questa
sezione danno il codice di uscita 1.

> **AVVISO:** Dati inviati a un host esterno. Senza `--server` né
> `BOMSCAN_SERVER_URL`, il rapporto va a `https://api.shieldbom.com`. Questo
> host non fa parte di questo repository. Impostare l'URL del server a ogni uso
> di `--sync`.

### Manca la chiave API

**Sintomo:**

```text
Error: --sync requires an API key. Set --api-key or BOMSCAN_API_KEY environment variable.
Register at your bomscan server: POST /api/v1/auth/register
```

**Causa:** `--sync` è stato indicato senza `--api-key` e senza
`BOMSCAN_API_KEY`. bomscan si ferma prima di leggere lo SBOM.

**Rimedio:**

1. Ottenere una chiave API dal proprio server (`POST /api/v1/auth/register`).

2. Impostare la chiave nell'ambiente:

   ```bash
   export BOMSCAN_API_KEY='<your-key>'
   ```

3. Eseguire di nuovo l'analisi.

### Il server rifiuta la chiave API

**Sintomo:** `Error: Authentication failed: invalid API key`.

**Causa:** Il server ha risposto HTTP 401. La chiave è sconosciuta a questo
server, è revocata o contiene caratteri in più.

**Rimedio:**

1. Verificare che `--server` punti al server che ha emesso la chiave.
2. Verificare che la chiave inizi con `sk_live_` e non contenga spazi né
   interruzioni di riga.
3. Se la chiave è andata persa, registrarsi di nuovo. Il server mostra una
   chiave una sola volta.

### Il server non è raggiungibile

**Sintomo:** `Error: Failed to connect to bomscan server`, seguito dalla causa.

**Causa:** L'URL è errato, il server è fermo, oppure un firewall blocca la
connessione. L'URL deve contenere lo schema, per esempio
`http://bomscan.example.internal:3000`.

**Rimedio:**

1. Verificare che il server sia in esecuzione:

   ```bash
   curl -sS http://bomscan.example.internal:3000/health
   ```

   La risposta corretta è `ok`.

2. Verificare che l'URL di `--server` abbia schema, host e porta corretti.

3. Con `https://`, verificare che il certificato del reverse proxy sia firmato
   da un'autorità di certificazione pubblica. bomscan considera attendibili solo
   i certificati radice Mozilla integrati.

### Il server rifiuta il rapporto

**Sintomo:** `Error: Server returned <status>: <body>`.

**Causa:** Il server ha risposto con uno stato che non è né 2xx né 401.

**Rimedio:** Cercare lo stato in
[Riferimento degli stati HTTP](#riferimento-degli-stati-http). Una causa
frequente è `413 Payload Too Large`: il server accetta un corpo della richiesta
di al massimo 2 MiB, e il rapporto di uno SBOM grande può essere più grande. In
questo caso, dividere lo SBOM e caricare ogni rapporto.

### La risposta non è leggibile

**Sintomo:** `Error: Failed to parse server response`.

**Causa:** Il server ha risposto 2xx, ma il corpo non è il JSON atteso. L'URL
può puntare a un altro servizio, per esempio una pagina web di un reverse proxy.

**Rimedio:** Verificare che `--server` punti a `bomscan-server` e non a un altro
servizio.

## Errori del server

`bomscan-server` è in ascolto su `0.0.0.0:3000` con HTTP non cifrato. Apre il
file SQLite `bomscan-server.db` nella sua directory di lavoro e lo crea se non
esiste. Indirizzo, porta e nome del file sono fissati nel codice. Impostare
`RUST_LOG=info` per vedere il messaggio di avvio
`bomscan server listening on 0.0.0.0:3000`.

### La porta 3000 è occupata

**Sintomo:** Il server si ferma subito con `Error: Address already in use` e un
numero di errore del sistema operativo.

**Causa:** La porta TCP 3000 è già usata da un altro processo (o da un secondo
`bomscan-server`).

**Rimedio:**

1. Trovare il processo che usa la porta:

   ```bash
   ss -ltnp 'sport = :3000'
   ```

2. Fermare quel processo, oppure spostarlo su un'altra porta.

3. Avviare di nuovo `bomscan-server`.

La porta è fissa. Per pubblicare l'API su un'altra porta, anteporre al server un
reverse proxy o una mappatura delle porte del container.

### Il file di database non può essere aperto

**Sintomo:** Il server si ferma subito con un messaggio `Error:` di SQLite, per
esempio `unable to open database file` o `attempt to write a readonly database`.

**Causa:** L'utente del servizio non può scrivere nella directory di lavoro o in
`bomscan-server.db`. SQLite crea anche file di journal accanto al file di
database, quindi la directory deve essere scrivibile.

**Rimedio:**

1. Trovare la directory di lavoro del servizio. Per un servizio systemd, leggere
   `WorkingDirectory=`:

   ```bash
   systemctl show -p WorkingDirectory bomscan-server.service
   ```

2. Verificare il proprietario e i permessi:

   ```bash
   ls -ld /var/lib/bomscan /var/lib/bomscan/bomscan-server.db
   ```

3. Assegnare la directory e il file all'utente del servizio.

4. Se l'host usa SELinux, cercare i rifiuti AVC (vedere
   [Controllo di accesso obbligatorio e filtraggio delle chiamate di sistema](#controllo-di-accesso-obbligatorio-e-filtraggio-delle-chiamate-di-sistema)).

5. Avviare di nuovo il server.

In questo esempio, `/var/lib/bomscan` è la directory di lavoro e
`bomscan-server.service` è il nome dell'unità. Usare i valori della propria
installazione.

> **AVVISO:** Non avviare per errore il server da un'altra directory. Il server
> crea allora un nuovo `bomscan-server.db` vuoto, e account e analisi sembrano
> persi. Si trovano ancora nel vecchio file.

### Una richiesta blocca tutte le richieste successive

**Sintomo:** Dopo una richiesta non riuscita, il server chiude senza risposta la
connessione di ogni richiesta successiva verso una route di database. `/health`
risponde ancora `ok`.

**Causa:** Il server usa una sola connessione SQLite dietro un lock. Se un
gestore di richieste si interrompe in modo inatteso mentre tiene il lock, il
lock diventa inutilizzabile per tutte le richieste successive.

**Rimedio:**

1. Cercare il primo errore nel log del server (vedere
   [Leggere il journal di systemd](#leggere-il-journal-di-systemd)).
2. Riavviare il server.
3. Segnalare il primo errore insieme alla richiesta che lo ha causato.

### Riferimento degli stati HTTP

| Stato | Corpo                                      | Causa                                                | Rimedio                                                                      |
| ----- | ------------------------------------------ | ---------------------------------------------------- | ---------------------------------------------------------------------------- |
| 400   | `{"error":"invalid email"}`                | `email` è vuoto o non contiene `@`                   | Inviare un indirizzo valido.                                                 |
| 400   | `{"error":"email already registered"}`     | L'indirizzo ha già un account                        | Usare la chiave esistente. Il server mostra una chiave una sola volta.       |
| 400   | testo semplice                             | Il corpo non è JSON valido                           | Verificare che il corpo sia JSON valido.                                     |
| 401   | `{"error":"missing Authorization header"}` | Manca l'intestazione `Authorization`                 | Inviare `Authorization: Bearer <api_key>`.                                   |
| 401   | `{"error":"invalid Authorization format"}` | L'intestazione non inizia con `Bearer` e uno spazio  | Inviare `Authorization: Bearer <api_key>`.                                   |
| 401   | `{"error":"invalid or revoked API key"}`   | La chiave è sconosciuta o revocata                   | Usare una chiave valida.                                                     |
| 401   | errore JSON                                | Percorso sconosciuto, inviato senza chiave valida    | Inviare una chiave valida, poi verificare il percorso.                       |
| 404   | vuoto                                      | Percorso sconosciuto, inviato con chiave valida      | Verificare che il percorso inizi con `/api/v1/` e sia scritto correttamente. |
| 404   | `{"error":"scan <id> not found"}`          | L'analisi non esiste o appartiene a un altro account | Usare un ID di `GET /api/v1/scans` dello stesso account.                     |
| 405   | vuoto, intestazione `Allow`                | Il percorso è noto, ma il metodo no                  | Usare un metodo dell'intestazione `Allow`.                                   |
| 413   | testo semplice                             | Il corpo supera i 2 MiB                              | Ridurre il corpo. Con `--sync`, dividere lo SBOM.                            |
| 415   | testo semplice                             | `Content-Type` non è `application/json`              | Inviare `Content-Type: application/json`.                                    |
| 422   | testo semplice                             | JSON valido con un campo mancante o errato           | Inviare i campi richiesti dall'endpoint (vedere `REFERENCE.md`).             |
| 500   | `{"error":"<message>"}`                    | Un errore del database                               | Leggere il log del server. Verificare il file di database.                   |

La descrizione completa dell'API si trova in [REFERENCE.md](../REFERENCE.md).

## Errori dell'output

### Il rapporto termina con `Broken pipe`

**Sintomo:** `bomscan scan` si ferma con `Error: Broken pipe (os error 32)` e il
codice di uscita 1. Il rapporto è troncato.

**Causa:** Il programma che legge l'output lo ha chiuso prima che bomscan
finisse di scrivere, per esempio `head`, `less` chiuso in anticipo o un passo
della CI che ha smesso di leggere. bomscan 0.3.8 e le versioni precedenti si
fermavano in questo caso con un panic (`failed printing to stdout`) e il codice
di uscita 101.

**Rimedio:**

1. Scrivere il rapporto in un file e leggere il file:

   ```bash
   bomscan scan sbom.json --format json > report.json
   ```

2. Se una pipeline deve usare il codice di uscita, non decidere in base a esso
   quando lo standard error mostra `Broken pipe`: il risultato dell'analisi non
   è completo.

## Errori della configurazione del progetto

### `bomscan init` rifiuta di scrivere un file

**Sintomo:** `Error: <path> already exists. Use --force to overwrite.` Il codice
di uscita è 1.

**Causa:** `bomscan init` non sostituisce un file esistente, per esempio
`bomscan.toml` o il file del workflow di CI.

**Rimedio:**

1. Confrontare il file esistente con il file che crea `init`.

2. Conservare il file esistente, oppure eseguire di nuovo il comando con
   `--force`:

   ```bash
   bomscan init --force
   ```

> **AVVISO:** `--force` sostituisce i file esistenti. Le modifiche fatte in
> questi file vanno perse. Eseguire il commit dei file nel controllo di versione
> prima di usare `--force`.

## Diagnostica Linux a livello di host

Per la risoluzione dei problemi a livello di host (CPU, memoria, disco, rete,
systemd, kernel), vedere [Trouble Shooting Linux](Trouble_Shooting_Linux.md).

## Leggere il journal di systemd

Per interrogare i log di servizi, kernel e avvio — filtri di priorità,
corrispondenze di campo, conservazione — vedere
[Operations & Security Guide journalctl](Operations_&_Security_Guide_journalctl.md).

## Problemi di accesso SSH

Per problemi di connessione, autenticazione, autorizzazione, inoltro e hardening
— compresi i percorsi di ripristino dopo un blocco dell'accesso — vedere
[Operations & Security Guide ssh](Operations_&_Security_Guide_ssh.md).

## Controllo di accesso obbligatorio e filtraggio delle chiamate di sistema

Per il MAC basato su etichette — contesti, booleani, etichette di porta, rifiuti
AVC — vedere
[Operations & Security Guide SELinux](Operations_&_Security_Guide_SELinux.md).
Per il filtraggio delle chiamate di sistema — liste di consentiti, la regola
ENOSYS, profili per container e systemd — vedere
[Operations & Security Guide seccomp](Operations_&_Security_Guide_seccomp.md).

## Rotazione dei log

Per la politica di rotazione, i file di stato e il locking, vedere
[Operations & Security Guide logrotate](Operations_&_Security_Guide_logrotate.md).

## Riferimenti

Specifiche e servizi:

- [Specifica SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/)
- [Panoramica della specifica CycloneDX](https://cyclonedx.org/specification/overview/)
- [Documentazione dell'API di OSV.dev](https://google.github.io/osv.dev/api/)
- [API delle vulnerabilità NVD 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Richiesta di una chiave API di NVD](https://nvd.nist.gov/developers/request-an-api-key)
- [Catalogo CISA delle vulnerabilità sfruttate note (KEV)](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: specifica di denominazione CPE 2.3](https://csrc.nist.gov/pubs/ir/7695/final)
- [Specifica Package URL (PURL)](https://github.com/package-url/purl-spec)
- [Cheat sheet OWASP sulla prevenzione delle entità esterne XML](https://cheatsheetseries.owasp.org/cheatsheets/XML_External_Entity_Prevention_Cheat_Sheet.html)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Librerie e strumenti:

- [tracing-subscriber `EnvFilter` (sintassi di `RUST_LOG`)](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
- [axum `DefaultBodyLimit` (limite di 2 MiB del corpo della richiesta)](https://docs.rs/axum/latest/axum/extract/struct.DefaultBodyLimit.html)
- [Codici di risultato e di errore di SQLite](https://www.sqlite.org/rescode.html)
- [Manuale di curl](https://curl.se/docs/manpage.html)
- [Pagina di manuale ss(8)](https://man7.org/linux/man-pages/man8/ss.8.html)
- [Manuale di systemctl](https://www.freedesktop.org/software/systemd/man/latest/systemctl.html)
- [GNU coreutils: utilità SHA-2 (`sha256sum`)](https://www.gnu.org/software/coreutils/manual/html_node/sha2-utilities.html)
- [GNU coreutils: invocazione di `ls`](https://www.gnu.org/software/coreutils/manual/html_node/ls-invocation.html)
- [Manuale di GNU grep](https://www.gnu.org/software/grep/manual/grep.html)
- [Pagina di manuale file(1)](https://man7.org/linux/man-pages/man1/file.1.html)

Documenti correlati in questo repository:

- [Riferimento di bomscan: comandi, opzioni e API HTTP](../REFERENCE.md)
- [Guida per l'utente](User_Guide.md)
- [Guida per l'amministratore](Administrator_Guide.md)
- [arc42, sezione 11: rischi e debito tecnico](arc42/en/11-risks-and-technical-debt.md)
- [Trouble Shooting Linux](Trouble_Shooting_Linux.md)
