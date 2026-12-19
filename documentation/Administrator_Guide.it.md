# Guida per l'amministratore di bomscan

[English](Administrator_Guide.md), [Deutsch](Administrator_Guide.de.md),
[Français](Administrator_Guide.fr.md), [Español](Administrator_Guide.es.md),
Italiano

Questa guida descrive la compilazione, l'installazione, la configurazione e
l'esercizio di bomscan 0.3.9. Copre il comando `bomscan` e l'API HTTP
`bomscan-server`. Copre anche il backup, il ripristino e la gestione delle
chiavi API.

Tutte le opzioni, i valori predefiniti e i campi dell'API sono nel
[riferimento](../REFERENCE.md). L'analisi di uno SBOM è descritta nella
[guida per l'utente](User_Guide.md). Le cause dei guasti sono descritte nella
[guida alla risoluzione dei problemi](Troubleshooting_Guide.md).

## Messaggi di sicurezza

Leggere questi messaggi prima di installare `bomscan-server`. I messaggi valgono
per tutta la guida.

**AVVISO:** Traffico di rete non cifrato. `bomscan-server` usa HTTP semplice su
`0.0.0.0:3000`. Le chiavi API e i rapporti di analisi sono leggibili in rete.
Mettere il server dietro un reverse proxy che termina TLS. Bloccare la porta
3000 per tutti gli altri host.

**AVVISO:** Registrazione aperta. Qualsiasi client che raggiunge il server può
creare un account e una chiave API. Il server non ha limiti di frequenza né
verifica dell'indirizzo e-mail. Consentire la connessione solo a client fidati.

**AVVISO:** Nessuna API per revocare le chiavi. Il server non ha alcun endpoint
che revochi o rinnovi una chiave API. Per revocare una chiave, modificare il
database a mano. Vedere [Revocare una chiave API](#revocare-una-chiave-api).

## Componenti

| Componente       | Tipo          | Dati                                                  |
| ---------------- | ------------- | ----------------------------------------------------- |
| `bomscan`        | Comando       | Dati locali sulle vulnerabilità in `~/.bomscan/`      |
| `bomscan-server` | API HTTP      | File SQLite `bomscan-server.db`                       |
| `bomscan-core`   | Libreria Rust | Nessuno. I due programmi sopra usano questa libreria. |

Il comando `bomscan` non ha bisogno del server. Il server serve solo per
`bomscan scan --sync`, che invia i rapporti di analisi a un server.

## Piattaforme supportate

La release su GitLab contiene binari `bomscan` precompilati per queste
destinazioni:

| Sistema | Architettura | Tripletta di destinazione    |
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

La CI esegue i test solo su `ubuntu-latest`. Le altre destinazioni si compilano
dal codice sorgente dove sono disponibili Rust e un compilatore C. Queste
destinazioni non sono testate.

I comandi `db` e le analisi offline trovano i dati locali tramite la variabile
d'ambiente `HOME`. Senza `HOME`, questi comandi falliscono. Su Windows,
impostare `HOME` prima di usarli.

## Distribuzione

### Prerequisiti

- Git.
- Una toolchain Rust con Cargo. La CI usa la toolchain stabile corrente. Il
  workspace non dichiara una versione minima di Rust.
- Un compilatore C. Il SQLite incluso e il provider TLS `ring` contengono codice
  C.
- Su Linux, `readelf` di GNU binutils, per il controllo dell'hardening.

### Compilare il comando dal codice sorgente

1. Scaricare il codice sorgente:

   ```bash
   git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
   cd ndaal_public_bomscan
   ```

2. Compilare il comando `bomscan`:

   ```bash
   cargo build --release --locked -p bomscan
   ```

3. Verificare che il binario si avvii:

   ```bash
   ./target/release/bomscan --version
   ```

4. Verificare che l'output sia `bomscan 0.3.9`.

5. Facoltativo: installare il binario in `$HOME/.cargo/bin`:

   ```bash
   cargo install --locked --path crates/bomscan-cli
   ```

### Compilare il server dal codice sorgente

La release su GitLab e crates.io non contengono il server. Compilare il server
dal codice sorgente.

1. Nella directory del codice sorgente, compilare il server:

   ```bash
   cargo build --release --locked -p bomscan-server
   ```

2. Copiare `target/release/bomscan-server` sull'host del server.

### Installare un binario rilasciato

Il repository principale è
[vPierre/ndaal_public_bomscan su GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan).
Il repository su GitHub è un mirror. Le release su GitLab sono le release di
riferimento. Usare una di queste procedure.

Per installare da crates.io, eseguire questo comando. Cargo compila il binario
dal codice sorgente, quindi servono i prerequisiti indicati sopra:

```bash
cargo install bomscan --locked
```

Per installare il binario precompilato con
[cargo-binstall](https://github.com/cargo-bins/cargo-binstall), eseguire questo
comando. `cargo binstall` non controlla i file di checksum:

```bash
cargo binstall bomscan
```

Per scaricare e verificare il binario precompilato:

1. Impostare la versione e la tripletta di destinazione dell'host:

   ```bash
   version=0.3.9
   target=x86_64-unknown-linux-musl
   base="https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases/v${version}/downloads"
   ```

2. Scaricare il binario e l'elenco dei checksum:

   ```bash
   curl -fLO "${base}/bomscan-${version}-${target}"
   curl -fLO "${base}/bomscan-${version}-SHA256SUMS.txt"
   ```

3. Verificare il binario. Su macOS, usare `shasum -a 256 -c -` al posto di
   `sha256sum -c -`:

   ```bash
   grep " bomscan-${version}-${target}\$" "bomscan-${version}-SHA256SUMS.txt" | sha256sum -c -
   ```

4. Verificare che l'output termini con `OK`. In caso contrario, non usare il
   binario.

5. Installare il binario:

   ```bash
   install -m 0755 "bomscan-${version}-${target}" "$HOME/.cargo/bin/bomscan"
   ```

Su Windows il binario ha il suffisso `.exe`. Ogni binario ha anche i file di
checksum `.sha-256`, `.sha-512`, `.sha3-512`, `.blake3-512` e `.shake256-512`.
Gli strumenti di rilascio sono descritti in
[release/README.md](../release/README.md).

Il workflow `.github/workflows/release.yml` del mirror su GitHub produce archivi
tar e zip all'invio di un tag `v*`. Non pubblica checksum né firme. Usare invece
la release su GitLab.

### Hardening dei binari

La compilazione di rilascio ha queste impostazioni:

| Impostazione                | Origine                            | Risultato                                                |
| --------------------------- | ---------------------------------- | -------------------------------------------------------- |
| mimalloc, modalità `secure` | `Cargo.toml`, entrambi i `main.rs` | Pagine di guardia e liste libere cifrate                 |
| `panic = "abort"`           | `[profile.release]`                | Un panic arresta il processo                             |
| `overflow-checks = true`    | `[profile.release]`                | Un overflow intero provoca un panic                      |
| `relro-level=full`          | `.cargo/config.toml`               | Full RELRO su tutte le destinazioni Linux                |
| `-z noexecstack`            | `.cargo/config.toml`               | Stack non eseguibile (NX) su tutte le destinazioni Linux |
| `-static-pie`               | `.cargo/config.toml`               | PIE sulle destinazioni musl                              |
| `-fstack-protector-strong`  | `.cargo/config.toml`, `[env]`      | Canary dello stack nel codice C sulle destinazioni Linux |

Le opzioni valgono solo quando Cargo compila per una tripletta di destinazione
Linux. Verificare l'hardening di ogni binario Linux prima di distribuirlo:

1. Eseguire il controllo sui binari:

   ```bash
   bash scripts/verify_elf_hardening.sh --no-emoji \
     target/release/bomscan target/release/bomscan-server
   ```

2. Verificare che il codice di uscita sia 0. Il codice 1 significa che manca
   PIE, Full RELRO o NX. Il codice 2 significa che manca `readelf`.

3. Se il codice di uscita non è 0, non distribuire il binario.

Le opzioni dello script sono descritte in
[verify_elf_hardening.README.md](../scripts/verify_elf_hardening.README.md).

## Riferimento di configurazione

Questa sezione dà un riepilogo. Gli elenchi completi sono nel
[riferimento](../REFERENCE.md).

### Variabili d'ambiente

| Variabile             | Usata da                    | Scopo                                             |
| --------------------- | --------------------------- | ------------------------------------------------- |
| `BOMSCAN_API_KEY`     | `scan --sync`               | Valore predefinito di `--api-key`                 |
| `BOMSCAN_SERVER_URL`  | `scan --sync`               | Valore predefinito di `--server`                  |
| `BOMSCAN_NVD_API_KEY` | `scan`                      | Chiave API NVD. Riduce la pausa tra le richieste. |
| `HOME`                | `scan --offline`, `db`      | Directory padre di `.bomscan/vuln.db`             |
| `RUST_LOG`            | `bomscan`, `bomscan-server` | Filtro dei log, per esempio `info` o `debug`      |

### Impostazioni del server

`bomscan-server` non ha opzioni da riga di comando e non legge alcun file di
configurazione. Il file `crates/bomscan-server/src/main.rs` fissa questi valori:

| Impostazione          | Valore                                                 |
| --------------------- | ------------------------------------------------------ |
| Indirizzo di ascolto  | `0.0.0.0:3000`, HTTP semplice                          |
| Database              | `bomscan-server.db` nella directory di lavoro corrente |
| Corpo della richiesta | Al massimo 2 MiB. Un corpo più grande dà HTTP 413.     |
| Log                   | `RUST_LOG`, output su stdout                           |

Per cambiare l'indirizzo o la porta bisogna modificare il codice sorgente.

### File di configurazione

`bomscan init` scrive `bomscan.toml`. Nella versione 0.3.9, `bomscan` non legge
questo file. Tutte le impostazioni vengono dalle opzioni e dalle variabili
d'ambiente.

### Server predefinito del comando

Il valore predefinito di `--server` è `https://api.shieldbom.com`. Questo host
non fa parte di questo repository.

> **AVVISO:** Dati inviati a un host esterno. Senza `--server` né
> `BOMSCAN_SERVER_URL`, `scan --sync` invia il rapporto completo a
> `https://api.shieldbom.com`. Su ogni host che usa `--sync`, impostare
> `BOMSCAN_SERVER_URL` sull'URL del proprio server.

## Eseguire il server

### Prerequisiti del server

- Il binario `bomscan-server`. Vedere
  [Compilare il server dal codice sorgente](#compilare-il-server-dal-codice-sorgente).
- Una directory per il database. L'utente del servizio deve poterci scrivere.
- Un reverse proxy che termina TLS, per esempio nginx.
- Un firewall che blocca la porta TCP 3000 per tutti gli host tranne il proxy.

### Avviare il server

Il server crea `bomscan-server.db` nella directory di lavoro corrente. Quindi la
directory di lavoro determina la posizione del database.

1. Andare nella directory dei dati:

   ```bash
   cd /var/lib/bomscan-server
   ```

2. Avviare il server con il livello di log `info`:

   ```bash
   RUST_LOG=info /usr/local/bin/bomscan-server
   ```

3. Verificare che il log mostri `bomscan server listening on 0.0.0.0:3000`.

4. In un secondo terminale, interrogare l'endpoint di stato:

   ```bash
   curl http://127.0.0.1:3000/health
   ```

5. Verificare che l'output sia `ok`.

Il server non ha uno spegnimento ordinato. Per arrestare il server, inviare
`SIGINT` o `SIGTERM`.

### Eseguire il server come servizio systemd

Questa unità è un esempio. Il progetto non la testa. `StateDirectory` crea
`/var/lib/bomscan-server`, e `WorkingDirectory` vi colloca il database.

```ini
[Unit]
Description=bomscan server
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/bomscan-server
Environment=RUST_LOG=info
DynamicUser=yes
StateDirectory=bomscan-server
WorkingDirectory=/var/lib/bomscan-server
UMask=0077
Restart=on-failure
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
PrivateDevices=yes

[Install]
WantedBy=multi-user.target
```

`Restart=on-failure` è importante. La compilazione di rilascio arresta il
processo in caso di panic (`panic = "abort"`). Senza una regola di riavvio, il
server resta fermo.

### Mettere il server dietro un reverse proxy TLS

Il server ascolta su tutte le interfacce. Solo una modifica del codice sorgente
può cambiarlo. Quindi il firewall e il proxy devono proteggere il server.

Questo esempio nginx mostra una configurazione del proxy per i passi seguenti.
Adattare il nome host, i percorsi dei certificati e la rete consentita.

```nginx
server {
    listen 443 ssl;
    server_name bomscan.example.com;
    ssl_certificate     /etc/ssl/bomscan/fullchain.pem;
    ssl_certificate_key /etc/ssl/bomscan/privkey.pem;
    client_max_body_size 2m;

    location = /api/v1/auth/register {
        allow 192.0.2.0/24;
        deny  all;
        proxy_pass http://127.0.0.1:3000;
    }

    location / {
        proxy_pass http://127.0.0.1:3000;
    }
}
```

1. Configurare il firewall per bloccare la porta TCP 3000 per tutti gli host
   tranne il proxy.

2. Configurare il proxy per terminare TLS e inoltrare le richieste alla porta
   3000\.

3. Nel proxy, impostare la dimensione massima del corpo della richiesta a 2 MiB
   o meno. Il server rifiuta corpi più grandi.

4. Facoltativo: nel proxy, limitare l'accesso a `POST /api/v1/auth/register`.
   Per esempio, consentire solo la rete degli amministratori.

5. Da un client, interrogare l'endpoint di stato attraverso il proxy:

   ```bash
   curl https://bomscan.example.com/health
   ```

6. Verificare che l'output sia `ok`.

7. Da un host che non è il proxy, verificare che una connessione alla porta 3000
   fallisca.

## Esercizio quotidiano

### Controllare l'aggiornamento automatico

Dalla versione 0.3.7, `bomscan` può sostituirsi con una release più recente dal
server di release GitLab. Lo fa solo quando un utente esegue
`bomscan --self-update`. Non si aggiorna mai in background.

Per vietare l'aggiornamento automatico su un host, impostare questa variabile
per tutti gli utenti, per esempio in `/etc/environment`:

```bash
BOMSCAN_NO_SELF_UPDATE=1
```

Allora `bomscan --self-update` rifiuta con il codice di uscita 3.
`bomscan --check-update` resta disponibile; non modifica nulla. Usare questa
impostazione quando un gestore di pacchetti o uno strumento di gestione della
configurazione gestisce il binario.

Per verificare da uno script se esiste una nuova release, usare il codice di
uscita:

```bash
bomscan --check-update
case $? in
  0) echo "aggiornato, oppure il server di aggiornamento non è raggiungibile" ;;
  10) echo "è disponibile una release più recente" ;;
esac
```

> **ATTENZIONE:** L'aggiornamento è verificato con il file di checksum SHA-256
> della stessa release. Questo prova l'integrità, non l'autenticità. La release
> non è firmata. Se serve l'autenticità, installare dai sorgenti o da un
> pacchetto verificato.

### Leggere i log

I due programmi scrivono i log su stdout tramite `tracing`. `RUST_LOG` imposta
il filtro. Senza `RUST_LOG`, vengono scritti solo gli errori.

| `RUST_LOG`    | Risultato                                                |
| ------------- | -------------------------------------------------------- |
| non impostata | Solo errori. Il server non scrive il messaggio di avvio. |
| `info`        | In più, il messaggio di avvio del server                 |
| `debug`       | Più dettagli, anche dalle librerie                       |

Il server non scrive una riga di log per ogni richiesta. Per registrare le
richieste, usare il log degli accessi del reverse proxy.

Se il server gira come servizio systemd, leggere il log con questo comando:

```bash
journalctl -u bomscan-server.service
```

### Monitorare il server

1. Inviare una richiesta all'endpoint di stato:

   ```bash
   curl http://127.0.0.1:3000/health
   ```

2. Verificare che l'output sia `ok` e che lo stato HTTP sia 200.

3. Se la richiesta fallisce, leggere il log e riavviare il server.

Il server usa una sola connessione SQLite per tutte le richieste. Il server
elabora le richieste una dopo l'altra. Una richiesta lenta ritarda tutte le
altre.

### Aggiornare i dati offline sulle vulnerabilità

Le analisi offline usano il file locale `~/.bomscan/vuln.db`. Un'analisi offline
dà un avviso quando i dati hanno 7 giorni o più. Si ferma con il codice di
uscita 2 quando i dati hanno 30 giorni o più, salvo con `--allow-stale`.

Eseguire questi passi su un host con connessione di rete verso `api.osv.dev`:

1. Scaricare i dati sulle vulnerabilità:

   ```bash
   bomscan db update
   ```

2. Mostrare lo stato dei dati locali:

   ```bash
   bomscan db info
   ```

3. Verificare che la riga `Last updated:` mostri la data corrente e che la riga
   `Last attempt:` termini con `(complete)`.

`db update` modifica `Last updated:` solo quando ogni pacchetto iniziale è stato
scaricato per intero. Altrimenti elenca i pacchetti non riusciti su stderr e
termina con il codice di uscita 2, così un job pianificato lo rileva. Come
pianificazione, eseguire `db update` almeno una volta alla settimana.

### Trasferire i dati sulle vulnerabilità a un host isolato

1. Sull'host connesso, esportare i dati:

   ```bash
   bomscan db export vuln-db.sqlite
   ```

2. Copiare `vuln-db.sqlite` sull'host isolato.

3. Sull'host isolato, importare il file:

   > **AVVISO:** Sostituzione dei dati. L'importazione sostituisce
   > `~/.bomscan/vuln.db`. Esportare prima i dati attuali se vanno conservati.

   ```bash
   bomscan db import vuln-db.sqlite
   ```

4. Verificare che l'output mostri `Database imported successfully.`

## Backup e ripristino

### Dati da salvare

| Dati                            | Posizione                                      | Contenuto                                           |
| ------------------------------- | ---------------------------------------------- | --------------------------------------------------- |
| Database del server             | `bomscan-server.db` nella directory del server | Account, hash delle chiavi API, rapporti di analisi |
| Dati locali sulle vulnerabilità | `~/.bomscan/vuln.db` di ogni utente            | Dati da `db update` o `db import`                   |

Il database del server è l'unica copia degli account e dei rapporti di analisi.
I dati locali sulle vulnerabilità si possono scaricare di nuovo con `db update`.

### Eseguire il backup del database del server

Il comando `sqlite3` crea una copia coerente mentre il server è in esecuzione.

1. Andare nella directory dei dati:

   ```bash
   cd /var/lib/bomscan-server
   ```

2. Creare una copia del database:

   ```bash
   sqlite3 bomscan-server.db ".backup 'bomscan-server.backup.db'"
   ```

3. Controllare la copia:

   ```bash
   sqlite3 bomscan-server.backup.db "PRAGMA integrity_check;"
   ```

4. Verificare che l'output sia `ok`.

5. Spostare la copia nello storage dei backup.

> **AVVISO:** Dati sensibili nel backup. Il backup contiene gli indirizzi
> e-mail, gli hash delle chiavi API e tutti i rapporti di analisi. Proteggere il
> backup con lo stesso controllo degli accessi del server. Cifrare lo storage
> dei backup.

Non copiare il file del database con `cp` mentre il server è in esecuzione. La
copia può essere incoerente.

### Ripristinare il database del server

> **AVVISO:** Perdita di dati. Il ripristino sostituisce tutti gli account, le
> chiavi API e le analisi con il contenuto del backup. I dati scritti dopo il
> backup vanno persi. Creare una copia del database attuale prima di iniziare.

1. Arrestare il server:

   ```bash
   systemctl stop bomscan-server.service
   ```

2. Creare una copia del database attuale:

   ```bash
   cp /var/lib/bomscan-server/bomscan-server.db /root/bomscan-server.old.db
   ```

3. Copiare il backup nella directory dei dati:

   ```bash
   cp bomscan-server.backup.db /var/lib/bomscan-server/bomscan-server.db
   ```

4. Avviare il server:

   ```bash
   systemctl start bomscan-server.service
   ```

5. Verificare che `GET /health` restituisca `ok`.

6. Verificare che una chiave API nota possa elencare le sue analisi con
   `GET /api/v1/scans`.

Il server non ha migrazioni dello schema. Ripristinare solo un backup della
stessa versione di bomscan.

### Eseguire il backup dei dati locali sulle vulnerabilità

1. Esportare i dati:

   ```bash
   bomscan db export vuln-db-backup.sqlite
   ```

2. Per ripristinare i dati, importare il file:

   ```bash
   bomscan db import vuln-db-backup.sqlite
   ```

Senza backup, eseguire `bomscan db update` per scaricare di nuovo i dati.

## Gestione dei segreti

### Chiavi API del server

L'endpoint `POST /api/v1/auth/register` crea un account e una chiave API.
L'endpoint non richiede autenticazione.

- La chiave ha la forma `sk_live_` seguita da 40 caratteri esadecimali. La
  chiave proviene da un generatore di numeri casuali crittograficamente sicuro.
- Il server mostra la chiave una sola volta, nella risposta alla registrazione.
- Il server conserva solo l'hash SHA-256 della chiave e i primi 15 caratteri
  (`key_prefix`). Il server non può mostrare di nuovo una chiave.
- Ogni indirizzo e-mail può registrarsi una sola volta. L'API non può dare una
  seconda chiave a un account.

Se un utente perde la chiave, nessuno può recuperarla. L'API non ha alcuna
funzione per emettere una chiave sostitutiva.

### Revocare una chiave API

La tabella `api_keys` ha la colonna `revoked_at`. Il server rifiuta una chiave
quando questa colonna ha un valore. Nessun endpoint e nessun comando scrive
questa colonna. Quindi bisogna scrivere la colonna con `sqlite3`.

> **AVVISO:** Perdita di accesso. Nessuno può riusare una chiave revocata, e
> l'API non può emettere una nuova chiave per lo stesso account. Eseguire il
> backup del database prima di iniziare. Vedere
> [Eseguire il backup del database del server](#eseguire-il-backup-del-database-del-server).

1. Andare nella directory dei dati:

   ```bash
   cd /var/lib/bomscan-server
   ```

2. Trovare la chiave dell'account:

   ```bash
   sqlite3 bomscan-server.db \
     "SELECT k.id, k.key_prefix, k.revoked_at FROM api_keys k
      JOIN accounts a ON a.id = k.account_id
      WHERE a.email = 'user@example.com';"
   ```

3. Scrivere l'ora di revoca per l'ID della chiave del passo 2:

   ```bash
   sqlite3 bomscan-server.db \
     "UPDATE api_keys SET revoked_at = datetime('now')
      WHERE id = 'key_00000000-0000-0000-0000-000000000000';"
   ```

4. Inviare una richiesta con la chiave revocata a `GET /api/v1/scans`.

5. Verificare che il server restituisca HTTP 401 con
   `invalid or revoked API key`.

La modifica ha effetto alla richiesta successiva. Non serve riavviare il server.

### Chiavi del comando

| Segreto               | Variabile             | Scopo                                   |
| --------------------- | --------------------- | --------------------------------------- |
| Chiave API del server | `BOMSCAN_API_KEY`     | Autenticazione per `scan --sync`        |
| Chiave API NVD        | `BOMSCAN_NVD_API_KEY` | Richieste NVD più rapide durante `scan` |

Applicare queste regole alle due chiavi:

- Impostare le chiavi come variabili d'ambiente o come segreti del sistema di
  CI. Non scrivere le chiavi in `bomscan.toml`, negli script o nel repository.
- Non usare `--api-key` su un host condiviso. Altri utenti possono leggere la
  riga di comando nell'elenco dei processi.
- Il comando invia la chiave API del server nell'header `Authorization`. Usare
  un URL `https://` in `--server` o `BOMSCAN_SERVER_URL`.
- Il comando invia la chiave API NVD solo a `services.nvd.nist.gov`. Un valore
  vuoto o non valido dà un avviso, e il comando non lo invia.

## Limiti noti

| Limite                                                               | Conseguenza per l'esercizio                          |
| -------------------------------------------------------------------- | ---------------------------------------------------- |
| Indirizzo, porta e percorso del database fissati nel codice sorgente | Usare un firewall, un proxy e la directory di lavoro |
| Solo HTTP semplice                                                   | Usare un reverse proxy TLS                           |
| Registrazione aperta, senza limiti di frequenza                      | Limitare l'accesso nel proxy o nel firewall          |
| Nessuna API per revocare o rinnovare le chiavi                       | Revocare le chiavi a mano con `sqlite3`              |
| Nessuna migrazione dello schema                                      | Ripristinare i backup solo nella stessa versione     |
| Una sola connessione al database per tutte le richieste              | Il server elabora le richieste una dopo l'altra      |
| Un panic arresta il processo del server                              | Usare un gestore di servizi che riavvia il server    |
| Nessun archivio di rilascio per il server                            | Compilare il server dal codice sorgente              |
| `scan --db` non viene letto                                          | Le analisi offline usano sempre `~/.bomscan/vuln.db` |

L'elenco completo dei rischi è in
[Rischi e debito tecnico](arc42/en/11-risks-and-technical-debt.md).

## Riferimenti

Documenti in questo repository:

- [Riferimento](../REFERENCE.md): tutti i comandi, le opzioni, le variabili
  d'ambiente e i campi dell'API.
- [Guida per l'utente](User_Guide.md): analisi, rapporti e uso in CI.
- [Guida alla risoluzione dei problemi](Troubleshooting_Guide.md): cause e
  correzioni dei guasti.
- [Vista di deployment](arc42/en/07-deployment-view.md): compilazione, rilascio
  ed esercizio nella documentazione di architettura.
- [Concetti trasversali](arc42/en/08-cross-cutting-concepts.md): sicurezza, log
  e gestione degli errori.
- [SECURITY.md](../SECURITY.md): come segnalare una vulnerabilità.
- [release/README.md](../release/README.md): gli strumenti di rilascio e i file
  di checksum.

Fonti esterne:

- [Il libro di Cargo: `cargo build` e `cargo install`](https://doc.rust-lang.org/cargo/)
- [cargo-binstall: installare binari Rust precompilati](https://github.com/cargo-bins/cargo-binstall)
- [GNU coreutils: `sha256sum`](https://www.gnu.org/software/coreutils/manual/html_node/sha2-utilities.html)
- [GitLab: release](https://docs.gitlab.com/user/project/releases/)
- [Opzioni di generazione del codice di rustc: `relro-level` e `relocation-model`](https://doc.rust-lang.org/rustc/codegen-options/index.html)
- [mimalloc: l'allocatore e la sua modalità sicura](https://github.com/microsoft/mimalloc)
- [GNU binutils: `readelf`](https://sourceware.org/binutils/docs/binutils/readelf.html)
- [axum: il framework HTTP del server](https://docs.rs/axum/latest/axum/)
- [tracing-subscriber: la sintassi `EnvFilter` di `RUST_LOG`](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
- [SQLite: il comando `sqlite3` e `.backup`](https://sqlite.org/cli.html)
- [SQLite: `PRAGMA integrity_check`](https://sqlite.org/pragma.html#pragma_integrity_check)
- [systemd: `systemd.service`](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html)
- [systemd: `systemd.exec`](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html)
- [systemd: `journalctl`](https://www.freedesktop.org/software/systemd/man/latest/journalctl.html)
- [nginx: il modulo proxy](https://nginx.org/en/docs/http/ngx_http_proxy_module.html)
- [nginx: `client_max_body_size`](https://nginx.org/en/docs/http/ngx_http_core_module.html#client_max_body_size)
- [nginx: `allow` e `deny`](https://nginx.org/en/docs/http/ngx_http_access_module.html)
- [curl: il manuale](https://curl.se/docs/manpage.html)
- [OSV.dev: l'API](https://google.github.io/osv.dev/api/)
- [NVD: l'API CVE 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [NIST FIPS 180-4: la funzione di hash SHA-256](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)
- [ASD-STE100: Simplified Technical English](https://www.asd-ste100.org/)
