# bomscan-Administratorhandbuch

[English](Administrator_Guide.md), Deutsch,
[Français](Administrator_Guide.fr.md), [Español](Administrator_Guide.es.md),
[Italiano](Administrator_Guide.it.md)

Dieses Handbuch beschreibt Bau, Installation, Konfiguration und Betrieb von
bomscan 0.3.9. Es behandelt das Kommando `bomscan` und die HTTP-API
`bomscan-server`. Außerdem behandelt es Sicherung, Wiederherstellung und die
Verwaltung der API-Schlüssel.

Alle Optionen, Standardwerte und API-Felder stehen in der
[Referenz](../REFERENCE.md). Das Scannen einer SBOM beschreibt das
[Benutzerhandbuch](User_Guide.md). Die Ursachen von Fehlern beschreibt das
[Handbuch zur Fehlerbehebung](Troubleshooting_Guide.md).

## Sicherheitshinweise

Diese Hinweise vor der Installation von `bomscan-server` lesen. Die Hinweise
gelten für das ganze Handbuch.

**HINWEIS:** Unverschlüsselter Netzwerkverkehr. `bomscan-server` verwendet
reines HTTP auf `0.0.0.0:3000`. API-Schlüssel und Scan-Berichte sind im Netzwerk
lesbar. Den Server hinter einen Reverse Proxy stellen, der TLS terminiert. Port
3000 für alle anderen Hosts sperren.

**HINWEIS:** Offene Registrierung. Jeder Client, der den Server erreicht, kann
ein Konto und einen API-Schlüssel anlegen. Der Server hat keine Ratenbegrenzung
und keine Prüfung der E-Mail-Adresse. Nur vertrauenswürdige Clients mit dem
Server verbinden lassen.

**HINWEIS:** Keine API zum Widerrufen von Schlüsseln. Der Server hat keinen
Endpunkt, der einen API-Schlüssel widerruft oder austauscht. Zum Widerrufen
eines Schlüssels die Datenbank von Hand ändern. Siehe
[API-Schlüssel widerrufen](#api-schl%C3%BCssel-widerrufen).

## Komponenten

| Komponente       | Typ             | Daten                                                        |
| ---------------- | --------------- | ------------------------------------------------------------ |
| `bomscan`        | Kommando        | Lokale Schwachstellendaten in `~/.bomscan/`                  |
| `bomscan-server` | HTTP-API        | SQLite-Datei `bomscan-server.db`                             |
| `bomscan-core`   | Rust-Bibliothek | Keine. Die beiden Programme oben verwenden diese Bibliothek. |

Das Kommando `bomscan` braucht den Server nicht. Der Server ist nur für
`bomscan scan --sync` nötig. Diese Option sendet Scan-Berichte an einen Server.

## Unterstützte Plattformen

Das GitLab-Release enthält vorgefertigte Binaries von `bomscan` für diese Ziele:

| Betriebssystem | Architektur | Target Triple                |
| -------------- | ----------- | ---------------------------- |
| Linux          | x86_64      | `x86_64-unknown-linux-musl`  |
| Linux          | arm64       | `aarch64-unknown-linux-musl` |
| macOS          | x86_64      | `x86_64-apple-darwin`        |
| macOS          | arm64       | `aarch64-apple-darwin`       |
| Windows        | x86_64      | `x86_64-pc-windows-gnu`      |
| Windows        | arm64       | `aarch64-pc-windows-gnullvm` |

Der Workflow `release.yml` auf dem GitHub-Spiegel baut Archive für
`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-musl`, `aarch64-apple-darwin`
und `x86_64-pc-windows-msvc`.

Die CI führt die Tests nur auf `ubuntu-latest` aus. Andere Ziele lassen sich aus
dem Quellcode bauen, wo Rust und ein C-Compiler verfügbar sind. Diese Ziele sind
nicht getestet.

Die `db`-Kommandos und Offline-Scans finden die lokalen Daten über die
Umgebungsvariable `HOME`. Ohne `HOME` schlagen diese Kommandos fehl. Unter
Windows `HOME` vor der Verwendung setzen.

## Bereitstellung

### Voraussetzungen

- Git.
- Eine Rust-Toolchain mit Cargo. Die CI verwendet die aktuelle stabile
  Toolchain. Der Workspace legt keine minimale Rust-Version fest.
- Ein C-Compiler. Das gebündelte SQLite und der TLS-Provider `ring` enthalten
  C-Code.
- Unter Linux `readelf` aus GNU binutils für die Härtungsprüfung.

### Kommando aus dem Quellcode bauen

1. Quellcode holen:

   ```bash
   git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
   cd ndaal_public_bomscan
   ```

2. Kommando `bomscan` bauen:

   ```bash
   cargo build --release --locked -p bomscan
   ```

3. Prüfen, dass das Binary startet:

   ```bash
   ./target/release/bomscan --version
   ```

4. Prüfen, dass die Ausgabe `bomscan 0.3.9` lautet.

5. Optional: Binary in `$HOME/.cargo/bin` installieren:

   ```bash
   cargo install --locked --path crates/bomscan-cli
   ```

### Server aus dem Quellcode bauen

Das GitLab-Release und crates.io enthalten den Server nicht. Den Server aus dem
Quellcode bauen.

1. Im Quellcodeverzeichnis den Server bauen:

   ```bash
   cargo build --release --locked -p bomscan-server
   ```

2. `target/release/bomscan-server` auf den Server-Host kopieren.

### Ein veröffentlichtes Binary installieren

Das primäre Repository ist
[vPierre/ndaal_public_bomscan auf GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan).
Das Repository auf GitHub ist ein Spiegel. Die GitLab-Releases sind die
maßgeblichen Releases. Eines dieser Verfahren verwenden.

Zum Installieren von crates.io dieses Kommando ausführen. Cargo baut das Binary
aus dem Quellcode; dafür sind die Voraussetzungen oben nötig:

```bash
cargo install bomscan --locked
```

Zum Installieren des vorgefertigten Binarys mit
[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) dieses Kommando
ausführen. `cargo binstall` prüft die Prüfsummendateien nicht:

```bash
cargo binstall bomscan
```

Zum Herunterladen und Prüfen des vorgefertigten Binarys:

1. Die Version und das Target Triple des Hosts setzen:

   ```bash
   version=0.3.9
   target=x86_64-unknown-linux-musl
   base="https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases/v${version}/downloads"
   ```

2. Das Binary und die Prüfsummenliste herunterladen:

   ```bash
   curl -fLO "${base}/bomscan-${version}-${target}"
   curl -fLO "${base}/bomscan-${version}-SHA256SUMS.txt"
   ```

3. Das Binary prüfen. Unter macOS `shasum -a 256 -c -` statt `sha256sum -c -`
   verwenden:

   ```bash
   grep " bomscan-${version}-${target}\$" "bomscan-${version}-SHA256SUMS.txt" | sha256sum -c -
   ```

4. Prüfen, dass die Ausgabe mit `OK` endet. Andernfalls das Binary nicht
   verwenden.

5. Das Binary installieren:

   ```bash
   install -m 0755 "bomscan-${version}-${target}" "$HOME/.cargo/bin/bomscan"
   ```

Unter Windows hat das Binary die Endung `.exe`. Zu jedem Binary gehören außerdem
die Prüfsummendateien `.sha-256`, `.sha-512`, `.sha3-512`, `.blake3-512` und
`.shake256-512`. Die Release-Werkzeuge beschreibt
[release/README.md](../release/README.md).

Der Workflow `.github/workflows/release.yml` auf dem GitHub-Spiegel baut beim
Pushen eines `v*`-Tags tar- und zip-Archive. Er veröffentlicht keine Prüfsummen
und keine Signaturen. Stattdessen das GitLab-Release verwenden.

### Härtung der Binaries

Der Release-Build hat diese Einstellungen:

| Einstellung                | Quelle                        | Ergebnis                                             |
| -------------------------- | ----------------------------- | ---------------------------------------------------- |
| mimalloc, Modus `secure`   | `Cargo.toml`, beide `main.rs` | Guard Pages und verschlüsselte Freilisten            |
| `panic = "abort"`          | `[profile.release]`           | Ein Panic beendet den Prozess                        |
| `overflow-checks = true`   | `[profile.release]`           | Ein Ganzzahlüberlauf löst einen Panic aus            |
| `relro-level=full`         | `.cargo/config.toml`          | Full RELRO auf allen Linux-Zielen                    |
| `-z noexecstack`           | `.cargo/config.toml`          | Nicht ausführbarer Stack (NX) auf allen Linux-Zielen |
| `-static-pie`              | `.cargo/config.toml`          | PIE auf den musl-Zielen                              |
| `-fstack-protector-strong` | `.cargo/config.toml`, `[env]` | Stack-Canaries im C-Code auf Linux-Zielen            |

Die Flags gelten nur, wenn Cargo für ein Linux-Target-Triple baut. Vor der
Bereitstellung die Härtung jedes Linux-Binarys prüfen:

1. Prüfung auf den Binaries ausführen:

   ```bash
   bash scripts/verify_elf_hardening.sh --no-emoji \
     target/release/bomscan target/release/bomscan-server
   ```

2. Prüfen, dass der Exit-Code 0 ist. Exit-Code 1 bedeutet, dass PIE, Full RELRO
   oder NX fehlt. Exit-Code 2 bedeutet, dass `readelf` fehlt.

3. Wenn der Exit-Code nicht 0 ist, das Binary nicht bereitstellen.

Die Optionen des Skripts stehen in
[verify_elf_hardening.README.md](../scripts/verify_elf_hardening.README.md).

## Konfigurationsreferenz

Dieser Abschnitt gibt eine Übersicht. Die vollständigen Listen stehen in der
[Referenz](../REFERENCE.md).

### Umgebungsvariablen

| Variable              | Verwendet von               | Zweck                                                    |
| --------------------- | --------------------------- | -------------------------------------------------------- |
| `BOMSCAN_API_KEY`     | `scan --sync`               | Standardwert für `--api-key`                             |
| `BOMSCAN_SERVER_URL`  | `scan --sync`               | Standardwert für `--server`                              |
| `BOMSCAN_NVD_API_KEY` | `scan`                      | NVD-API-Schlüssel. Verkürzt die Pause zwischen Abfragen. |
| `HOME`                | `scan --offline`, `db`      | Übergeordnetes Verzeichnis von `.bomscan/vuln.db`        |
| `RUST_LOG`            | `bomscan`, `bomscan-server` | Log-Filter, zum Beispiel `info` oder `debug`             |

### Servereinstellungen

`bomscan-server` hat keine Kommandozeilenoptionen und liest keine
Konfigurationsdatei. Die Datei `crates/bomscan-server/src/main.rs` legt diese
Werte fest:

| Einstellung    | Wert                                                |
| -------------- | --------------------------------------------------- |
| Listen-Adresse | `0.0.0.0:3000`, reines HTTP                         |
| Datenbank      | `bomscan-server.db` im aktuellen Arbeitsverzeichnis |
| Request-Body   | Höchstens 2 MiB. Ein größerer Body ergibt HTTP 413. |
| Logging        | `RUST_LOG`, Ausgabe auf stdout                      |

Eine Änderung der Adresse oder des Ports erfordert eine Änderung des Quellcodes.

### Konfigurationsdateien

`bomscan init` schreibt `bomscan.toml`. In Version 0.3.9 liest `bomscan` diese
Datei nicht. Alle Einstellungen kommen aus Optionen und Umgebungsvariablen.

### Standardserver des Kommandos

Der Standardwert von `--server` ist `https://api.shieldbom.com`. Dieser Host
gehört nicht zu diesem Repository.

> **HINWEIS:** Datenübertragung an einen externen Host. Ohne `--server` oder
> `BOMSCAN_SERVER_URL` sendet `scan --sync` den vollständigen Bericht an
> `https://api.shieldbom.com`. Auf jedem Host, der `--sync` verwendet,
> `BOMSCAN_SERVER_URL` auf die URL des eigenen Servers setzen.

## Server betreiben

### Voraussetzungen für den Server

- Das Binary `bomscan-server`. Siehe
  [Server aus dem Quellcode bauen](#server-aus-dem-quellcode-bauen).
- Ein Verzeichnis für die Datenbank. Der Dienstbenutzer braucht Schreibrechte
  darauf.
- Ein Reverse Proxy, der TLS terminiert, zum Beispiel nginx.
- Eine Firewall, die TCP-Port 3000 für alle Hosts außer dem Proxy sperrt.

### Server starten

Der Server legt `bomscan-server.db` im aktuellen Arbeitsverzeichnis an. Das
Arbeitsverzeichnis bestimmt also den Ort der Datenbank.

1. In das Datenverzeichnis wechseln:

   ```bash
   cd /var/lib/bomscan-server
   ```

2. Server mit dem Log-Level `info` starten:

   ```bash
   RUST_LOG=info /usr/local/bin/bomscan-server
   ```

3. Prüfen, dass das Log `bomscan server listening on 0.0.0.0:3000` zeigt.

4. In einem zweiten Terminal den Health-Endpunkt abfragen:

   ```bash
   curl http://127.0.0.1:3000/health
   ```

5. Prüfen, dass die Ausgabe `ok` lautet.

Der Server hat kein geordnetes Herunterfahren. Zum Beenden des Servers `SIGINT`
oder `SIGTERM` senden.

### Server als systemd-Dienst betreiben

Diese Unit ist ein Beispiel. Das Projekt testet sie nicht. `StateDirectory` legt
`/var/lib/bomscan-server` an, und `WorkingDirectory` legt die Datenbank dort ab.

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

`Restart=on-failure` ist wichtig. Der Release-Build beendet den Prozess bei
einem Panic (`panic = "abort"`). Ohne Neustartregel bleibt der Server gestoppt.

### Server hinter einen TLS-Reverse-Proxy stellen

Der Server bindet an alle Schnittstellen. Das lässt sich nur durch eine Änderung
des Quellcodes ändern. Daher müssen Firewall und Proxy den Server schützen.

Dieses nginx-Beispiel zeigt eine Proxy-Konfiguration für die folgenden Schritte.
Hostnamen, Zertifikatspfade und das erlaubte Netz anpassen.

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

1. Firewall so konfigurieren, dass sie TCP-Port 3000 für alle Hosts außer dem
   Proxy sperrt.

2. Proxy so konfigurieren, dass er TLS terminiert und Anfragen an Port 3000
   weiterleitet.

3. Im Proxy die maximale Größe des Request-Body auf 2 MiB oder weniger setzen.
   Der Server lehnt größere Bodys ab.

4. Optional: im Proxy den Zugriff auf `POST /api/v1/auth/register` begrenzen.
   Zum Beispiel nur das Netz der Administratoren zulassen.

5. Von einem Client den Health-Endpunkt über den Proxy abfragen:

   ```bash
   curl https://bomscan.example.com/health
   ```

6. Prüfen, dass die Ausgabe `ok` lautet.

7. Von einem Host, der nicht der Proxy ist, prüfen, dass eine Verbindung zu Port
   3000 fehlschlägt.

## Täglicher Betrieb

### Selbstaktualisierung steuern

Ab Version 0.3.7 kann sich `bomscan` durch ein neueres Release vom
GitLab-Release-Server ersetzen. Das geschieht nur, wenn ein Benutzer
`bomscan --self-update` ausführt. Es gibt keine Aktualisierung im Hintergrund.

Um die Selbstaktualisierung auf einem Host zu verbieten, diese Variable für alle
Benutzer setzen, zum Beispiel in `/etc/environment`:

```bash
BOMSCAN_NO_SELF_UPDATE=1
```

Dann lehnt `bomscan --self-update` mit dem Exit-Code 3 ab.
`bomscan --check-update` bleibt verfügbar; es ändert nichts. Diese Einstellung
verwenden, wenn ein Paketmanager oder ein Konfigurationsmanagement das
Binärprogramm verwaltet.

Um aus einem Skript auf ein neues Release zu prüfen, den Exit-Code verwenden:

```bash
bomscan --check-update
case $? in
  0) echo "aktuell, oder der Update-Server ist nicht erreichbar" ;;
  10) echo "ein neueres Release ist verfügbar" ;;
esac
```

> **VORSICHT:** Die Aktualisierung wird gegen die SHA-256-Prüfsummendatei
> desselben Releases geprüft. Das belegt Integrität, nicht Authentizität. Das
> Release ist nicht signiert. Wenn Authentizität nötig ist, aus dem Quellcode
> oder aus einem geprüften Paket installieren.

### Logs lesen

Beide Programme schreiben ihre Logs über `tracing` auf stdout. `RUST_LOG` setzt
den Filter. Ohne `RUST_LOG` erscheinen nur Fehler.

| `RUST_LOG`    | Ergebnis                                            |
| ------------- | --------------------------------------------------- |
| nicht gesetzt | Nur Fehler. Der Server schreibt keine Startmeldung. |
| `info`        | Zusätzlich die Startmeldung des Servers             |
| `debug`       | Mehr Details, auch aus den Bibliotheken             |

Der Server schreibt keine Log-Zeile pro Anfrage. Zum Aufzeichnen der Anfragen
das Access-Log des Reverse Proxy verwenden.

Wenn der Server als systemd-Dienst läuft, das Log mit diesem Kommando lesen:

```bash
journalctl -u bomscan-server.service
```

### Server überwachen

1. Anfrage an den Health-Endpunkt senden:

   ```bash
   curl http://127.0.0.1:3000/health
   ```

2. Prüfen, dass die Ausgabe `ok` und der HTTP-Status 200 ist.

3. Wenn die Anfrage fehlschlägt, das Log lesen und den Server neu starten.

Der Server verwendet eine SQLite-Verbindung für alle Anfragen. Der Server
bearbeitet die Anfragen nacheinander. Eine langsame Anfrage verzögert alle
anderen Anfragen.

### Offline-Schwachstellendaten aktualisieren

Offline-Scans verwenden die lokale Datei `~/.bomscan/vuln.db`. Ein Offline-Scan
gibt eine Warnung aus, wenn die Daten 7 Tage oder älter sind. Er bricht mit
Exit-Code 2 ab, wenn die Daten 30 Tage oder älter sind, außer mit
`--allow-stale`.

Diese Schritte auf einem Host mit Netzwerkverbindung zu `api.osv.dev` ausführen:

1. Schwachstellendaten herunterladen:

   ```bash
   bomscan db update
   ```

2. Status der lokalen Daten anzeigen:

   ```bash
   bomscan db info
   ```

3. Prüfen, dass die Zeile `Last updated:` das aktuelle Datum zeigt und die Zeile
   `Last attempt:` mit `(complete)` endet.

`db update` ändert `Last updated:` nur, wenn jedes Startpaket vollständig
abgerufen wurde. Andernfalls nennt es die fehlgeschlagenen Pakete auf stderr und
endet mit Exit-Code 2, sodass ein geplanter Job das erkennt. Als Zeitplan
`db update` mindestens einmal pro Woche ausführen.

### Schwachstellendaten auf einen isolierten Host übertragen

1. Auf dem verbundenen Host die Daten exportieren:

   ```bash
   bomscan db export vuln-db.sqlite
   ```

2. `vuln-db.sqlite` auf den isolierten Host kopieren.

3. Auf dem isolierten Host die Datei importieren:

   > **HINWEIS:** Ersetzen der Daten. Der Import ersetzt `~/.bomscan/vuln.db`.
   > Die aktuellen Daten vorher exportieren, wenn sie erhalten bleiben müssen.

   ```bash
   bomscan db import vuln-db.sqlite
   ```

4. Prüfen, dass die Ausgabe `Database imported successfully.` zeigt.

## Sicherung und Wiederherstellung

### Zu sichernde Daten

| Daten                      | Ort                                      | Inhalt                                          |
| -------------------------- | ---------------------------------------- | ----------------------------------------------- |
| Serverdatenbank            | `bomscan-server.db` im Serververzeichnis | Konten, Hashes der API-Schlüssel, Scan-Berichte |
| Lokale Schwachstellendaten | `~/.bomscan/vuln.db` jedes Benutzers     | Daten aus `db update` oder `db import`          |

Die Serverdatenbank ist die einzige Kopie der Konten und der Scan-Berichte. Die
lokalen Schwachstellendaten lassen sich mit `db update` erneut herunterladen.

### Serverdatenbank sichern

Das Kommando `sqlite3` erstellt eine konsistente Kopie, während der Server
läuft.

1. In das Datenverzeichnis wechseln:

   ```bash
   cd /var/lib/bomscan-server
   ```

2. Kopie der Datenbank erstellen:

   ```bash
   sqlite3 bomscan-server.db ".backup 'bomscan-server.backup.db'"
   ```

3. Kopie prüfen:

   ```bash
   sqlite3 bomscan-server.backup.db "PRAGMA integrity_check;"
   ```

4. Prüfen, dass die Ausgabe `ok` lautet.

5. Kopie in den Sicherungsspeicher verschieben.

> **HINWEIS:** Vertrauliche Daten in der Sicherung. Die Sicherung enthält die
> E-Mail-Adressen, die Hashes der API-Schlüssel und alle Scan-Berichte. Die
> Sicherung mit derselben Zugriffskontrolle wie den Server schützen. Den
> Sicherungsspeicher verschlüsseln.

Die Datenbankdatei nicht mit `cp` kopieren, während der Server läuft. Die Kopie
kann inkonsistent sein.

### Serverdatenbank wiederherstellen

> **HINWEIS:** Datenverlust. Die Wiederherstellung ersetzt alle Konten,
> API-Schlüssel und Scans durch den Inhalt der Sicherung. Daten, die nach der
> Sicherung geschrieben wurden, gehen verloren. Vor dem Start eine Kopie der
> aktuellen Datenbank erstellen.

1. Server stoppen:

   ```bash
   systemctl stop bomscan-server.service
   ```

2. Kopie der aktuellen Datenbank erstellen:

   ```bash
   cp /var/lib/bomscan-server/bomscan-server.db /root/bomscan-server.old.db
   ```

3. Sicherung in das Datenverzeichnis kopieren:

   ```bash
   cp bomscan-server.backup.db /var/lib/bomscan-server/bomscan-server.db
   ```

4. Server starten:

   ```bash
   systemctl start bomscan-server.service
   ```

5. Prüfen, dass `GET /health` die Antwort `ok` gibt.

6. Prüfen, dass ein bekannter API-Schlüssel mit `GET /api/v1/scans` seine Scans
   auflisten kann.

Der Server hat keine Schemamigration. Nur eine Sicherung aus derselben Version
von bomscan wiederherstellen.

### Lokale Schwachstellendaten sichern

1. Daten exportieren:

   ```bash
   bomscan db export vuln-db-backup.sqlite
   ```

2. Zum Wiederherstellen der Daten die Datei importieren:

   ```bash
   bomscan db import vuln-db-backup.sqlite
   ```

Ohne Sicherung die Daten mit `bomscan db update` erneut herunterladen.

## Verwaltung von Geheimnissen

### API-Schlüssel des Servers

Der Endpunkt `POST /api/v1/auth/register` legt ein Konto und einen API-Schlüssel
an. Der Endpunkt braucht keine Authentifizierung.

- Der Schlüssel hat die Form `sk_live_` gefolgt von 40 Hexadezimalzeichen. Der
  Schlüssel stammt aus einem kryptografisch sicheren Zufallszahlengenerator.
- Der Server zeigt den Schlüssel nur einmal, in der Antwort auf die
  Registrierung.
- Der Server speichert nur den SHA-256-Hash des Schlüssels und die ersten 15
  Zeichen (`key_prefix`). Der Server kann einen Schlüssel nicht erneut zeigen.
- Jede E-Mail-Adresse kann sich nur einmal registrieren. Die API kann einem
  Konto keinen zweiten Schlüssel geben.

Wenn ein Benutzer den Schlüssel verliert, lässt sich der Schlüssel nicht
wiederherstellen. Die API hat keine Funktion für einen Ersatzschlüssel.

### API-Schlüssel widerrufen

Die Tabelle `api_keys` hat die Spalte `revoked_at`. Der Server lehnt einen
Schlüssel ab, wenn diese Spalte einen Wert hat. Kein Endpunkt und kein Kommando
schreibt diese Spalte. Daher die Spalte mit `sqlite3` schreiben.

> **HINWEIS:** Verlust des Zugangs. Ein widerrufener Schlüssel ist nicht wieder
> verwendbar, und die API kann für dasselbe Konto keinen neuen Schlüssel
> ausgeben. Vor dem Start die Datenbank sichern. Siehe
> [Serverdatenbank sichern](#serverdatenbank-sichern).

1. In das Datenverzeichnis wechseln:

   ```bash
   cd /var/lib/bomscan-server
   ```

2. Schlüssel des Kontos suchen:

   ```bash
   sqlite3 bomscan-server.db \
     "SELECT k.id, k.key_prefix, k.revoked_at FROM api_keys k
      JOIN accounts a ON a.id = k.account_id
      WHERE a.email = 'user@example.com';"
   ```

3. Widerrufszeit für die Schlüssel-ID aus Schritt 2 schreiben:

   ```bash
   sqlite3 bomscan-server.db \
     "UPDATE api_keys SET revoked_at = datetime('now')
      WHERE id = 'key_00000000-0000-0000-0000-000000000000';"
   ```

4. Mit dem widerrufenen Schlüssel eine Anfrage an `GET /api/v1/scans` senden.

5. Prüfen, dass der Server HTTP 401 mit `invalid or revoked API key` gibt.

Die Änderung wirkt bei der nächsten Anfrage. Ein Neustart des Servers ist nicht
nötig.

### Schlüssel des Kommandos

| Geheimnis                 | Variable              | Zweck                                  |
| ------------------------- | --------------------- | -------------------------------------- |
| API-Schlüssel des Servers | `BOMSCAN_API_KEY`     | Authentifizierung für `scan --sync`    |
| NVD-API-Schlüssel         | `BOMSCAN_NVD_API_KEY` | Schnellere NVD-Abfragen während `scan` |

Für die beiden Schlüssel gelten diese Regeln:

- Die Schlüssel als Umgebungsvariablen oder als Secrets des CI-Systems setzen.
  Die Schlüssel nicht in `bomscan.toml`, in Skripte oder in das Repository
  schreiben.
- `--api-key` nicht auf einem gemeinsam genutzten Host verwenden. Andere
  Benutzer können die Kommandozeile in der Prozessliste lesen.
- Das Kommando sendet den API-Schlüssel des Servers im Header `Authorization`.
  In `--server` oder `BOMSCAN_SERVER_URL` eine `https://`-URL verwenden.
- Das Kommando sendet den NVD-API-Schlüssel nur an `services.nvd.nist.gov`. Ein
  leerer oder ungültiger Wert ergibt eine Warnung, und das Kommando sendet ihn
  nicht.

## Bekannte Einschränkungen

| Einschränkung                                                | Folge für den Betrieb                              |
| ------------------------------------------------------------ | -------------------------------------------------- |
| Adresse, Port und Datenbankpfad sind im Quellcode festgelegt | Firewall, Proxy und Arbeitsverzeichnis verwenden   |
| Nur reines HTTP                                              | Einen TLS-Reverse-Proxy verwenden                  |
| Offene Registrierung, keine Ratenbegrenzung                  | Zugriff im Proxy oder in der Firewall begrenzen    |
| Keine API zum Widerrufen oder Austauschen von Schlüsseln     | Schlüssel von Hand mit `sqlite3` widerrufen        |
| Keine Schemamigration                                        | Sicherungen nur in dieselbe Version zurückspielen  |
| Eine Datenbankverbindung für alle Anfragen                   | Der Server bearbeitet Anfragen nacheinander        |
| Ein Panic beendet den Serverprozess                          | Einen Dienstmanager mit Neustart verwenden         |
| Kein Release-Archiv für den Server                           | Den Server aus dem Quellcode bauen                 |
| `scan --db` wird nicht gelesen                               | Offline-Scans verwenden immer `~/.bomscan/vuln.db` |

Die vollständige Liste der Risiken steht unter
[Risiken und technische Schulden](arc42/en/11-risks-and-technical-debt.md).

## Referenzen

Dokumente in diesem Repository:

- [Referenz](../REFERENCE.md): alle Kommandos, Optionen, Umgebungsvariablen und
  API-Felder.
- [Benutzerhandbuch](User_Guide.md): Scans, Berichte und CI-Einsatz.
- [Handbuch zur Fehlerbehebung](Troubleshooting_Guide.md): Ursachen und
  Korrekturen von Fehlern.
- [Verteilungssicht](arc42/en/07-deployment-view.md): Bau, Release und Betrieb
  in der Architekturdokumentation.
- [Querschnittliche Konzepte](arc42/en/08-cross-cutting-concepts.md):
  Sicherheit, Logging und Fehlerbehandlung.
- [SECURITY.md](../SECURITY.md): Melden einer Schwachstelle.
- [release/README.md](../release/README.md): die Release-Werkzeuge und die
  Prüfsummendateien.

Externe Quellen:

- [Das Cargo-Buch: `cargo build` und `cargo install`](https://doc.rust-lang.org/cargo/)
- [cargo-binstall: vorgefertigte Rust-Binaries installieren](https://github.com/cargo-bins/cargo-binstall)
- [GNU coreutils: `sha256sum`](https://www.gnu.org/software/coreutils/manual/html_node/sha2-utilities.html)
- [GitLab: Releases](https://docs.gitlab.com/user/project/releases/)
- [Codegenerierungsoptionen von rustc: `relro-level` und `relocation-model`](https://doc.rust-lang.org/rustc/codegen-options/index.html)
- [mimalloc: der Allokator und sein Secure-Modus](https://github.com/microsoft/mimalloc)
- [GNU binutils: `readelf`](https://sourceware.org/binutils/docs/binutils/readelf.html)
- [axum: das HTTP-Framework des Servers](https://docs.rs/axum/latest/axum/)
- [tracing-subscriber: die `EnvFilter`-Syntax von `RUST_LOG`](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
- [SQLite: das Kommando `sqlite3` und `.backup`](https://sqlite.org/cli.html)
- [SQLite: `PRAGMA integrity_check`](https://sqlite.org/pragma.html#pragma_integrity_check)
- [systemd: `systemd.service`](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html)
- [systemd: `systemd.exec`](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html)
- [systemd: `journalctl`](https://www.freedesktop.org/software/systemd/man/latest/journalctl.html)
- [nginx: das Proxy-Modul](https://nginx.org/en/docs/http/ngx_http_proxy_module.html)
- [nginx: `client_max_body_size`](https://nginx.org/en/docs/http/ngx_http_core_module.html#client_max_body_size)
- [nginx: `allow` und `deny`](https://nginx.org/en/docs/http/ngx_http_access_module.html)
- [curl: das Handbuch](https://curl.se/docs/manpage.html)
- [OSV.dev: die API](https://google.github.io/osv.dev/api/)
- [NVD: die CVE-API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [NIST FIPS 180-4: die Hashfunktion SHA-256](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)
- [ASD-STE100: Simplified Technical English](https://www.asd-ste100.org/)
