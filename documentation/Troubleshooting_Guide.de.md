# bomscan-Handbuch zur Fehlerbehebung

Dieses Handbuch hilft beim Finden und Beheben von Fehlern in bomscan 0.3.9: dem
Kommandozeilenwerkzeug `bomscan` und der HTTP-API `bomscan-server`. Jeder
Eintrag nennt das Symptom (die sichtbare Meldung), die Ursache und die Abhilfe.
Die Meldungen stammen wörtlich aus dem Quellcode.

Für Fehler des Hosts (CPU, Speicher, Datenträger, Netzwerk, systemd, Kernel)
siehe die Abschnitte am Ende dieses Handbuchs.

## Verwendung dieses Handbuchs

1. Exit-Code des Befehls ermitteln (siehe [Exit-Codes](#exit-codes)).
2. Die Meldung auf der Standardfehlerausgabe ermitteln.
3. Dieses Handbuch nach dem Anfang der Meldung durchsuchen.
4. Die Schritte der Abhilfe ausführen.
5. Den Befehl erneut ausführen und prüfen, dass die Meldung nicht mehr
   erscheint.

## Exit-Codes

`bomscan scan` verwendet diese Exit-Codes:

| Code | Bedeutung                                                                                                                             |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------- |
| 0    | Der Scan ist vollständig. Keine Schwachstelle ab dem Schwellenwert `--severity` und kein Lizenzproblem.                               |
| 1    | Der Scan ist vollständig und hat Schwachstellen ab dem Schwellenwert oder Lizenzprobleme gefunden. Außerdem: siehe Hinweis.           |
| 2    | Die Eingabe ist ungültig, die Offline-Datenbank ist zu alt, oder der Scan ist unvollständig (eine oder mehr Abfragen fehlgeschlagen). |

> **HINWEIS:** Exit-Code 1 hat zwei Bedeutungen. Laut `--help` führen Fehler zu
> Exit-Code 2. Das gilt nur für Eingabefehler, eine veraltete Offline-Datenbank
> und Scan-Lücken. Andere Fehler beenden das Programm mit Exit-Code 1, demselben
> Code wie für «Befunde über dem Schwellenwert». Beispiele sind `--sync` ohne
> API-Schlüssel, ein fehlgeschlagener Upload und eine fehlende
> Offline-Datenbank. In einer CI-Pipeline vor der Auswertung von Code 1 als
> Befund die Standardfehlerausgabe lesen.

Diese Fehler führen zu Exit-Code 1 und beginnen mit `Error:`:

- Fehler von `bomscan db update`, `db export` und `db import`.
- Eine fehlende Offline-Datenbank bei `bomscan scan --offline`.
- Alle Fehler von `--sync`.
- Fehler von `bomscan init`.
- Eine Standardausgabe, die geschlossen wird, bevor der Bericht geschrieben ist,
  zum Beispiel bei `bomscan scan ... | head`:
  `Error: Broken pipe (os error 32)`.

`bomscan validate` endet mit Exit-Code 2 und der Meldung `Validation failed:`,
wenn die Datei kein gültiges SBOM ist.

## Diagnosedaten sammeln

Diese Schritte vor dem Melden eines Problems ausführen.

1. Die Version notieren:

   ```bash
   bomscan version
   ```

2. Den Zustand der Offline-Datenbank notieren:

   ```bash
   bomscan db info
   ```

3. Die SBOM-Datei ohne Schwachstellenabfrage validieren:

   ```bash
   bomscan validate sbom.cdx.json
   ```

4. Den Scan mit Debug-Protokollen erneut ausführen. Der Protokollfilter ist die
   Umgebungsvariable `RUST_LOG`:

   ```bash
   RUST_LOG=debug bomscan scan sbom.cdx.json
   ```

   Die Protokollzeilen gehen zusammen mit dem Bericht auf die Standardausgabe.
   Zum Sammeln von Protokollen das Standard-Tabellenformat verwenden. Die
   Protokolle nicht als JSON-Bericht verwenden.

5. Den Exit-Code notieren:

   ```bash
   echo "$?"
   ```

## Fehler der Eingabedatei

`bomscan scan` und `bomscan validate` lesen die SBOM-Datei mit demselben Parser.
Die Fehler in diesem Abschnitt führen zu Exit-Code 2.

### Die Datei ist nicht lesbar

**Symptom:** `Error: Failed to read metadata: <path>: No such file or directory`
oder `Error: Failed to read file: <path>: ...`.

**Ursache:** Der Pfad ist falsch, der Benutzer darf die Datei nicht lesen, oder
die Datei ist kein gültiger UTF-8-Text.

**Abhilfe:**

1. Prüfen, dass der Pfad stimmt.

2. Prüfen, dass der Benutzer die Datei lesen darf:

   ```bash
   ls -l sbom.cdx.json
   ```

3. Prüfen, dass die Datei UTF-8-Text ist:

   ```bash
   file sbom.cdx.json
   ```

### Die Datei ist größer als 50 MiB

**Symptom:** `Error: Input file too large: <n> bytes (max 50 MB)`.

**Ursache:** bomscan liest keine Dateien über 50 MiB (52.428.800 Byte). Diese
Grenze schützt den Prozess vor Speichererschöpfung.

**Abhilfe:**

1. Prüfen, dass die Datei ein SBOM ist und kein Archiv oder Protokoll.
2. Das SBOM in kleinere SBOMs aufteilen, zum Beispiel ein SBOM je Image oder je
   Teilprojekt.
3. Jedes kleinere SBOM scannen.

### Das SBOM hat mehr als 100.000 Komponenten

**Symptom:** `Error: Too many components: <n> (max 100,000)`.

**Ursache:** bomscan akzeptiert kein SBOM mit mehr als 100.000 Komponenten.

**Abhilfe:** Das SBOM in kleinere SBOMs aufteilen. Jedes kleinere SBOM scannen.

### bomscan erkennt das Format nicht

**Symptom:**
`Error: Unsupported SBOM format: Could not detect format for: <path>`.

**Ursache:** bomscan ermittelt das Format zuerst aus dem Dateinamen, dann aus
dem Inhalt:

| Dateiname endet auf      | Format         |
| ------------------------ | -------------- |
| `.spdx.json`             | SPDX JSON      |
| `.spdx`, `.spdx.tv`      | SPDX Tag-Value |
| `.cdx.json`, `.bom.json` | CycloneDX JSON |
| `.cdx.xml`, `.bom.xml`   | CycloneDX XML  |

| Inhalt                                                               | Format         |
| -------------------------------------------------------------------- | -------------- |
| JSON-Objekt mit dem Schlüssel `spdxVersion`                          | SPDX JSON      |
| JSON-Objekt mit dem Schlüssel `bomFormat`                            | CycloneDX JSON |
| Text, der mit `SPDXVersion:` beginnt                                 | SPDX Tag-Value |
| Text, der mit `<` beginnt und `cyclonedx` (kleingeschrieben) enthält | CycloneDX XML  |

Trifft keine Regel zu, ist das Format unbekannt.

**Abhilfe:**

1. Die Datei mit einer der Endungen aus der ersten Tabelle umbenennen.
2. Ist das Umbenennen nicht möglich, prüfen, dass der Inhalt einer der Regeln
   aus der zweiten Tabelle entspricht.
3. Prüfen, dass die Datei SPDX 2.3 oder CycloneDX 1.4 bis 1.7 ist. Andere
   Formate liest bomscan nicht.

### Der Parser weist den Inhalt zurück

**Symptom:** Eine dieser Meldungen:

- `Error: Failed to parse SBOM: SPDX JSON: <detail>`
- `Error: Failed to parse SBOM: CycloneDX JSON: <detail>`
- `Error: Failed to parse SBOM: CycloneDX XML: <detail>`

**Ursache:** Dateiname oder Inhalt haben einen Parser ausgewählt, aber der
Inhalt ist für dieses Format ungültig. Eine häufige Ursache ist eine falsche
Endung, zum Beispiel XML-Inhalt in einer Datei mit dem Namen `sbom.cdx.json`.

**Abhilfe:**

1. `<detail>` lesen. Es nennt die Zeile, die Spalte oder das fehlerhafte Feld.
2. Prüfen, dass die Endung zum Inhalt passt.
3. Das SBOM mit dem SBOM-Generator neu erzeugen.
4. Mit `bomscan validate <file>` prüfen, dass die Datei korrekt ist.

### Die XML-Datei enthält eine DOCTYPE- oder ENTITY-Deklaration

**Symptom:**

```text
Error: Failed to parse SBOM: XML DOCTYPE/ENTITY declarations are not allowed for security reasons
```

**Ursache:** Die CycloneDX-XML-Datei enthält den Text `<!DOCTYPE` oder
`<!ENTITY` (groß oder klein geschrieben, an beliebiger Stelle, auch in einem
Kommentar). bomscan weist diese Deklarationen zurück, um Angriffe über externe
XML-Entitäten (XXE) und Entitätsexpansion zu verhindern.

**Abhilfe:**

1. Die Deklaration finden:

   ```bash
   grep -n -i -e '<!DOCTYPE' -e '<!ENTITY' sbom.cdx.xml
   ```

2. Prüfen, dass die Datei aus einer vertrauenswürdigen Quelle stammt.

3. Das SBOM ohne Dokumenttyp-Deklaration neu erzeugen oder CycloneDX JSON
   verwenden.

> **HINWEIS:** Die Deklaration nicht aus einem SBOM entfernen, dem nicht
> vertraut wird. Eine unerwartete Entitätsdeklaration kann ein Angriff sein.
> Zuerst die Herkunft der Datei klären.

### Das SBOM enthält keine Komponenten

**Symptom:**
`Warning: No components found in SBOM file. The file may be malformed or empty.`
Der Exit-Code ist 2.

**Ursache:** Der Parser hat die Datei fehlerfrei gelesen, aber keine Komponente
gefunden. Beispiele: eine CycloneDX-Datei ohne Array `components` oder eine
SPDX-Datei ohne Pakete. Für ein leeres SBOM führt bomscan keine
Schwachstellenabfrage aus.

**Abhilfe:**

1. Prüfen, dass der SBOM-Generator die Abhängigkeiten des Projekts gefunden hat.
2. Prüfen, dass die Komponenten im obersten Array `components` (CycloneDX) oder
   in `packages` (SPDX) stehen.
3. Das SBOM neu erzeugen.

## Fehler bei der Schwachstellenabfrage

Ein Online-Scan sendet Abfragen an diese Dienste:

| Dienst   | Verwendet für                                                                                           |
| -------- | ------------------------------------------------------------------------------------------------------- |
| OSV.dev  | Komponenten mit einer Package-URL (PURL) eines Typs, den OSV.dev abdeckt                                |
| NVD      | Komponenten ohne PURL, mit einem PURL-Typ, den OSV.dev nicht abdeckt, oder alle Komponenten bei `--nvd` |
| CISA KEV | Den Katalog bekannter ausgenutzter Schwachstellen, für die Befunde                                      |

Eine fehlgeschlagene Abfrage stoppt den Scan nicht. bomscan erfasst sie als
Scan-Lücke.

### Der Scan ist unvollständig (Exit-Code 2)

**Symptom:**

```text
Warning: SCAN INCOMPLETE - <n> vulnerability lookup(s) failed or were not possible. The result is NOT evidence of absence of vulnerabilities (exit code 2).
  - <component> @ <version> [<source>]: <reason>
```

bomscan zeigt die ersten 10 Lücken und danach `... and <n> more`.

**Ursache:** Eine oder mehr Abfragen haben kein Ergebnis geliefert. Der Bericht
ist unvollständig. bomscan endet auch bei vorhandenen Befunden mit Exit-Code 2,
weil dem Ergebnis nicht zu trauen ist.

**Abhilfe:** Den `<reason>` in dieser Tabelle suchen und die zugehörige Abhilfe
ausführen.

| Grund                                                                  | Abhilfe                                                                                           |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| `no version in SBOM; not queried`                                      | Die Version der Komponente im SBOM ergänzen.                                                      |
| `not queried: OSV.dev unreachable or not responding`                   | Siehe [OSV.dev oder NVD ist nicht erreichbar](#osvdev-oder-nvd-ist-nicht-erreichbar).             |
| `not queried: NVD unreachable or not responding`                       | Siehe [OSV.dev oder NVD ist nicht erreichbar](#osvdev-oder-nvd-ist-nicht-erreichbar).             |
| `request timed out`, `could not connect`, `request failed`             | Siehe [OSV.dev oder NVD ist nicht erreichbar](#osvdev-oder-nvd-ist-nicht-erreichbar).             |
| `unreadable response`                                                  | Den Scan später wiederholen. Der Dienst hat eine für bomscan unlesbare Antwort gesendet.          |
| `HTTP <code>` (other status)                                           | Den Scan später wiederholen. Der Dienst hat einen Fehlerstatus gesendet.                          |
| `rate limited (HTTP 429); set BOMSCAN_NVD_API_KEY or retry later`      | Siehe [NVD ist langsam oder begrenzt die Rate](#nvd-ist-langsam-oder-begrenzt-die-rate).          |
| `HTTP 403; check BOMSCAN_NVD_API_KEY or retry later`                   | Siehe [NVD ist langsam oder begrenzt die Rate](#nvd-ist-langsam-oder-begrenzt-die-rate).          |
| `results truncated ...`                                                | Siehe [Die Ergebnisse sind abgeschnitten](#die-ergebnisse-sind-abgeschnitten).                    |
| `catalogue unavailable; known-exploited status not checked` (CISA KEV) | Siehe [Der CISA-KEV-Katalog ist nicht verfügbar](#der-cisa-kev-katalog-ist-nicht-verf%C3%BCgbar). |

> **HINWEIS:** Einen Scan mit Exit-Code 2 nicht als sauberes Ergebnis
> akzeptieren. Ein fehlender Befund belegt nicht, dass die Komponente keine
> Schwachstelle hat.

### OSV.dev oder NVD ist nicht erreichbar

**Symptom:** Scan-Lücken mit dem Grund `could not connect`, `request timed out`
oder `request failed`, gefolgt von Lücken mit dem Grund
`not queried: OSV.dev unreachable or not responding` oder
`not queried: NVD unreachable or not responding`. Der Exit-Code ist 2.

**Ursache:** Der Host kann keine HTTPS-Verbindung zu `api.osv.dev` oder
`services.nvd.nist.gov` aufbauen. Nach 3 aufeinanderfolgenden Fehlern, weil ein
Host nicht erreichbar ist, fragt bomscan diesen Dienst nicht mehr ab. Die
übrigen Komponenten erfasst es als Lücken. Das verhindert, dass ein CI-Job auf
viele Zeitüberschreitungen wartet.

**Abhilfe:**

1. Prüfen, dass der Host die Dienste auflösen und erreichen kann:

   ```bash
   curl -sS -o /dev/null -w '%{http_code}\n' https://api.osv.dev/v1/query \
     -H 'Content-Type: application/json' -d '{}'
   curl -sS -o /dev/null -w '%{http_code}\n' \
     'https://services.nvd.nist.gov/rest/json/cves/2.0?resultsPerPage=1'
   ```

   Jeder HTTP-Statuscode zeigt, dass die Verbindung funktioniert. `000` zeigt,
   dass die Verbindung fehlgeschlagen ist.

2. Prüfen, dass die Firewall ausgehenden TCP-Port 443 zu diesen Hosts erlaubt.

3. DNS-Auflösung und Netzwerkpfad prüfen. Siehe
   [Diagnose auf Linux-Host-Ebene](#diagnose-auf-linux-host-ebene).

4. Hat der Host keinen Internetzugang, einen Offline-Scan verwenden. Siehe
   [Fehler der Offline-Datenbank](#fehler-der-offline-datenbank).

### TLS scheitert hinter einem prüfenden Proxy

**Symptom:** Alle Online-Abfragen scheitern mit `request failed` oder
`could not connect`, aber `curl` auf dieselbe URL funktioniert auf demselben
Host.

**Ursache:** bomscan vertraut nur den Mozilla-Stammzertifikaten, die in die
Binärdatei eingebaut sind. Den Zertifikatsspeicher des Betriebssystems verwendet
es nicht. Ein Netzwerkgerät, das TLS prüft und Zertifikate mit einer privaten
Zertifizierungsstelle signiert, ist nicht vertrauenswürdig. Eine
Zertifizierungsstelle lässt sich in bomscan nicht hinzufügen.

**Abhilfe:**

1. Den Netzwerkadministrator bitten, `api.osv.dev`, `services.nvd.nist.gov` und
   `www.cisa.gov` von der TLS-Prüfung auszunehmen.
2. Ist das nicht möglich, den Scan auf einem Host mit direktem Internetzugang
   ausführen oder einen Offline-Scan verwenden.

### NVD ist langsam oder begrenzt die Rate

**Symptom:** Der Scan dauert lange, wenn viele Komponenten an NVD gehen. Oder
Scan-Lücken haben den Grund
`rate limited (HTTP 429); set BOMSCAN_NVD_API_KEY or retry later` oder
`HTTP 403; check BOMSCAN_NVD_API_KEY or retry later`.

**Ursache:** NVD begrenzt die Anfragerate. bomscan sendet jeweils eine Anfrage:

| Bedingung                         | Pause zwischen Anfragen |
| --------------------------------- | ----------------------- |
| Kein NVD-API-Schlüssel            | 6,5 s                   |
| `BOMSCAN_NVD_API_KEY` ist gesetzt | 0,65 s                  |

bomscan versucht jede Seite bis zu 3-mal nach HTTP 429, einem Serverfehler (5xx)
oder einer Zeitüberschreitung. HTTP 403 zeigt meist einen API-Schlüssel, den NVD
nicht akzeptiert. Ist der Schlüssel leer oder enthält er Zeichen, die in einem
HTTP-Header ungültig sind, zeigt bomscan diese Meldung:

```text
Warning: BOMSCAN_NVD_API_KEY is empty or contains invalid characters; querying NVD without an API key.
```

**Abhilfe:**

1. Einen NVD-API-Schlüssel bei NVD beantragen.

2. Den Schlüssel in der Umgebung des Scans setzen:

   ```bash
   export BOMSCAN_NVD_API_KEY='<your-key>'
   ```

3. Prüfen, dass der Schlüssel keine Leerzeichen oder Zeilenumbrüche enthält.

4. Jeder Komponente, die eine PURL hat, diese PURL hinzufügen. Komponenten mit
   einer PURL eines Typs, den OSV.dev abdeckt, gehen an OSV.dev, nicht an NVD.

5. `--nvd` nur verwenden, wenn NVD für alle Komponenten abgefragt werden muss.

> **HINWEIS:** Den NVD-API-Schlüssel geheim halten. Ihn nicht in eine CI-Datei,
> ein Skript oder ein Protokoll schreiben. Den Geheimnisspeicher des CI-Systems
> verwenden.

### Die Ergebnisse sind abgeschnitten

**Symptom:** Eine Scan-Lücke mit einem dieser Gründe:

```text
results truncated (more than 10 result pages)
results truncated (<n> of <total> CVEs read); add a CPE to this SBOM entry to narrow the lookup
```

Der erste Grund kommt von OSV.dev, der zweite von NVD.

**Ursache:** Die Abfrage hat mehr Ergebnisse geliefert, als bomscan für eine
Komponente liest. Bei NVD tritt das meist bei einer Stichwortsuche auf: eine
Komponente ohne CPE wird über ihren Namen gesucht, und ein häufiger Name trifft
viele CVEs. bomscan behält die gelesenen Befunde, erfasst die Komponente aber
als Lücke.

**Abhilfe:**

1. Der Komponente im SBOM eine CPE hinzufügen (Feld `cpe` in CycloneDX, externe
   Referenz in SPDX).
2. Der Komponente eine PURL hinzufügen, falls sie eine hat.
3. Den Scan erneut ausführen.

### Der CISA-KEV-Katalog ist nicht verfügbar

**Symptom:** Eine Scan-Lücke
`[CISA KEV]: catalogue unavailable; known-exploited status not checked`.

**Ursache:** bomscan konnte den CISA-Katalog bekannter ausgenutzter
Schwachstellen nicht von `www.cisa.gov` laden oder lesen. Ohne den Katalog kann
der Bericht nicht zeigen, welche Befunde bekanntermaßen ausgenutzt werden.
bomscan erfasst diese Lücke nur, wenn der Scan Befunde hat.

**Abhilfe:**

1. Prüfen, dass der Host den Katalog erreicht:

   ```bash
   curl -sS -o /dev/null -w '%{http_code}\n' \
     https://www.cisa.gov/sites/default/files/feeds/known_exploited_vulnerabilities.json
   ```

2. Ist das Ergebnis nicht `200`, den Scan später wiederholen.

### Debian- oder Ubuntu-Komponenten sind nicht verifiziert

**Symptom:**

```text
Note: <n> Debian/Ubuntu component(s) have no source package information (no usable `upstream` qualifier) and no findings. ...
```

Der Exit-Code ändert sich nicht.

**Ursache:** OSV.dev speichert Debian- und Ubuntu-Schwachstellen unter dem Namen
des Quellpakets. Die PURL der Komponente nennt nur den Namen des Binärpakets und
hat keinen Qualifier `upstream`. Für einen unbekannten Namen kann OSV.dev «keine
Schwachstellen» antworten.

**Abhilfe:** Das SBOM mit einem Generator erzeugen, der in Debian- und
Ubuntu-PURLs den Qualifier `upstream` schreibt, zum Beispiel
`pkg:deb/debian/libssl3@3.0.11-1~deb12u2?upstream=openssl`.

## Fehler der Offline-Datenbank

`bomscan scan --offline` verwendet die lokale SQLite-Datenbank
`~/.bomscan/vuln.db`. Das Verzeichnis ergibt sich aus der Umgebungsvariablen
`HOME`. Um eine andere Datenbankdatei zu lesen, übergeben Sie sie mit `--db`,
zum Beispiel `bomscan scan --offline --db /srv/bomscan/vuln.db sbom.json`. Die
folgenden Prüfungen gelten dann für diese Datei. `--db` ohne `--offline` ist ein
Bedienungsfehler (Exit-Code 2).

### Die Datenbank existiert nicht

**Symptom:**

```text
Error: Database error: Local vulnerability database not found at <path>. Run 'bomscan db update' first.
```

Der Exit-Code ist 1.

**Ursache:** Die Datei `~/.bomscan/vuln.db` existiert für den Benutzer nicht,
der den Scan ausführt. Ein CI-Runner oder ein Dienstkonto hat oft ein anderes
`HOME` als das Konto, das die Datenbank erzeugt hat.

**Abhilfe:**

1. Den erwarteten Speicherort anzeigen:

   ```bash
   bomscan db info
   ```

2. Einen dieser Schritte ausführen:

   - Auf einem Host mit Internetzugang `bomscan db update` ausführen.
   - Auf einem Host ohne Internetzugang eine exportierte Datenbank importieren
     (siehe
     [Der Import weist die Datei zurück](#der-import-weist-die-datei-zur%C3%BCck)).

3. Den Scan als derselbe Benutzer mit demselben `HOME` ausführen.

### Die Datenbank ist zu alt

**Symptom:**

```text
Error: Vulnerability database is <n> days old (last updated >30 days ago).
Run 'bomscan db update' to refresh, or pass --allow-stale to override.
```

Der Exit-Code ist 2.

Bei 7 bis 29 Tagen zeigt bomscan nur
`Warning: Vulnerability database is <n> days old. Run 'bomscan db update' to refresh.`

**Ursache:** Der Wert `last_updated` in der Datenbank liegt 30 Tage oder mehr in
der Vergangenheit. Eine alte Datenbank enthält keine neuen Schwachstellen.

**Abhilfe:**

1. Die Datenbank aktualisieren:

   ```bash
   bomscan db update
   ```

2. Auf einem isolierten Host einen neuen Export importieren.

3. `--allow-stale` nur verwenden, wenn akzeptiert ist, dass neue Schwachstellen
   im Ergebnis fehlen. Diese Entscheidung dokumentieren.

### Die Aktualisierung ist unvollständig

**Symptom:** `bomscan db update` zeigt Zeilen wie `FAILED: request timed out`,
`FAILED: HTTP <code>` oder
`FAILED: results truncated (more than 10 result pages)`, danach
`Warning: UPDATE INCOMPLETE` mit der Liste der fehlgeschlagenen Pakete, und
endet mit Exit-Code 2.

**Ursache:** Mindestens ein Startpaket konnte nicht bis zur letzten
Ergebnisseite abgerufen werden. bomscan behält die gelesenen Meldungen, ändert
aber `last_updated` nicht: `bomscan db info` zeigt unter `Last updated` das
frühere Datum und unter `Seed packages` die fehlgeschlagenen Pakete. Ein
langsames Netzwerk kann Zeitüberschreitungen verursachen: Jede Anfrage hat 30
Sekunden.

**Abhilfe:**

1. Die Liste der fehlgeschlagenen Pakete lesen.
2. Ist ein Grund `could not connect`, `request timed out` oder `HTTP`, das
   Netzwerkproblem beheben (siehe
   [OSV.dev oder NVD ist nicht erreichbar](#osvdev-oder-nvd-ist-nicht-erreichbar)).
3. `bomscan db update` erneut ausführen.
4. Prüfen, dass `bomscan db info` nach `Last attempt` den Wert `(complete)`
   zeigt.

> **HINWEIS:** Die Offline-Datenbank deckt weniger ab als ein Online-Scan.
> Komponenten, die nicht in der Datenbank stehen, ergeben keine Befunde. Ein
> sauberes Offline-Ergebnis ist kein vollständiger Scan.

### Das Home-Verzeichnis ist unbekannt

**Symptom:** `Error: Could not determine home directory (HOME not set)`. Der
Exit-Code ist 1.

**Ursache:** Die Umgebungsvariable `HOME` ist nicht gesetzt. Das kommt in
manchen Container-Images, systemd-Diensten und Cron-Jobs vor.

**Abhilfe:** `HOME` auf ein Verzeichnis setzen, in das der Benutzer schreiben
darf:

```bash
export HOME=/var/lib/bomscan
bomscan db info
```

### Das Datenbankverzeichnis lässt sich nicht anlegen

**Symptom:** `Error: Failed to create DB directory: <path>: Permission denied`
oder `Error: Database error: Failed to open DB: <detail>`.

**Ursache:** Der Benutzer darf nicht in `$HOME` schreiben, oder
`~/.bomscan/vuln.db` gehört einem anderen Benutzer.

**Abhilfe:**

1. Eigentümer und Berechtigungen prüfen:

   ```bash
   ls -ld "$HOME" "$HOME/.bomscan" "$HOME/.bomscan/vuln.db"
   ```

2. Verzeichnis und Datei dem Benutzer übergeben, der bomscan ausführt, oder
   `HOME` auf ein Verzeichnis setzen, das diesem Benutzer gehört.

### Der Export scheitert

**Symptom:** Eine dieser Meldungen:

```text
Error: Local vulnerability database not found at <path>.
Run 'bomscan db update' first to download vulnerability data.
Error: Failed to copy database from <source> to <target>
```

**Ursache:** Es gibt keine lokale Datenbank, oder der Zielpfad ist nicht
beschreibbar.

**Abhilfe:**

1. `bomscan db update` ausführen.

2. Prüfen, dass das Zielverzeichnis existiert und der Benutzer hineinschreiben
   darf.

3. Den Export erneut ausführen:

   ```bash
   bomscan db export bomscan-vuln.db
   ```

### Der Import weist die Datei zurück

**Symptom:** Eine dieser Meldungen. Der Exit-Code ist 1.

- `Error: Import file not found: <path>`
- `Error: Database error: File is not a valid SQLite database: <detail>`
- `Error: Database error: Failed to query database schema: <detail>`
- `Error: Invalid bomscan database: missing 'vulnerabilities' table.`
- `Error: Invalid bomscan database: missing 'metadata' table.`
- `Error: Database error: Invalid bomscan database: 'vulnerabilities'`
  `table has unexpected schema: <detail>`

**Ursache:** Die Datei ist keine Datenbank, die `bomscan db export` erzeugt hat,
oder die Datei wurde bei der Übertragung beschädigt.

**Abhilfe:**

1. Prüfen, dass die Datei mit `bomscan db export` erzeugt wurde.

2. Eine Prüfsumme der Datei auf dem Quell- und dem Zielhost vergleichen:

   ```bash
   sha256sum bomscan-vuln.db
   ```

3. Stimmen die Prüfsummen nicht überein, die Datei erneut übertragen.

4. Die Datei importieren:

   ```bash
   bomscan db import bomscan-vuln.db
   ```

> **HINWEIS:** Der Import ersetzt `~/.bomscan/vuln.db`. Die aktuelle Datenbank
> vorher exportieren, wenn sie erhalten bleiben soll.

## Fehler beim Hochladen (`--sync`)

`bomscan scan --sync` sendet den Bericht an `POST /api/v1/scans` auf dem Server
aus `--server` oder `BOMSCAN_SERVER_URL`. Alle Fehler in diesem Abschnitt führen
zu Exit-Code 1.

> **HINWEIS:** Daten gehen an einen externen Host. Ohne `--server` oder
> `BOMSCAN_SERVER_URL` geht der Bericht an `https://api.shieldbom.com`. Dieser
> Host ist nicht Teil dieses Repositorys. Bei jeder Verwendung von `--sync` die
> Server-URL setzen.

### Der API-Schlüssel fehlt

**Symptom:**

```text
Error: --sync requires an API key. Set --api-key or BOMSCAN_API_KEY environment variable.
Register at your bomscan server: POST /api/v1/auth/register
```

**Ursache:** `--sync` wurde ohne `--api-key` und ohne `BOMSCAN_API_KEY`
angegeben. bomscan bricht ab, bevor es das SBOM liest.

**Abhilfe:**

1. Einen API-Schlüssel vom eigenen Server beziehen
   (`POST /api/v1/auth/register`).

2. Den Schlüssel in der Umgebung setzen:

   ```bash
   export BOMSCAN_API_KEY='<your-key>'
   ```

3. Den Scan erneut ausführen.

### Der Server lehnt den API-Schlüssel ab

**Symptom:** `Error: Authentication failed: invalid API key`.

**Ursache:** Der Server hat mit HTTP 401 geantwortet. Der Schlüssel ist diesem
Server unbekannt, widerrufen oder enthält zusätzliche Zeichen.

**Abhilfe:**

1. Prüfen, dass `--server` auf den Server zeigt, der den Schlüssel ausgegeben
   hat.
2. Prüfen, dass der Schlüssel mit `sk_live_` beginnt und keine Leerzeichen oder
   Zeilenumbrüche enthält.
3. Ist der Schlüssel verloren, erneut registrieren. Der Server zeigt einen
   Schlüssel nur einmal.

### Der Server ist nicht erreichbar

**Symptom:** `Error: Failed to connect to bomscan server`, gefolgt von der
Ursache.

**Ursache:** Die URL ist falsch, der Server ist gestoppt, oder eine Firewall
blockiert die Verbindung. Die URL muss das Schema enthalten, zum Beispiel
`http://bomscan.example.internal:3000`.

**Abhilfe:**

1. Prüfen, dass der Server läuft:

   ```bash
   curl -sS http://bomscan.example.internal:3000/health
   ```

   Die korrekte Antwort ist `ok`.

2. Prüfen, dass die URL in `--server` Schema, Host und Port korrekt enthält.

3. Bei `https://` prüfen, dass das Zertifikat des Reverse Proxy von einer
   öffentlichen Zertifizierungsstelle signiert ist. bomscan vertraut nur den
   mitgelieferten Mozilla-Stammzertifikaten.

### Der Server weist den Bericht zurück

**Symptom:** `Error: Server returned <status>: <body>`.

**Ursache:** Der Server hat mit einem Status geantwortet, der weder 2xx noch 401
ist.

**Abhilfe:** Den Status in
[Referenz der HTTP-Statuscodes](#referenz-der-http-statuscodes) suchen. Eine
häufige Ursache ist `413 Payload Too Large`: der Server akzeptiert einen
Anfragekörper von höchstens 2 MiB, und der Bericht eines großen SBOM kann größer
sein. In diesem Fall das SBOM aufteilen und jeden Bericht einzeln hochladen.

### Die Antwort ist nicht lesbar

**Symptom:** `Error: Failed to parse server response`.

**Ursache:** Der Server hat mit 2xx geantwortet, aber der Körper ist nicht das
erwartete JSON. Die URL kann auf einen anderen Dienst zeigen, zum Beispiel auf
eine Webseite eines Reverse Proxy.

**Abhilfe:** Prüfen, dass `--server` auf `bomscan-server` zeigt und nicht auf
einen anderen Dienst.

## Fehler des Servers

`bomscan-server` lauscht auf `0.0.0.0:3000` mit unverschlüsseltem HTTP. Er
öffnet die SQLite-Datei `bomscan-server.db` in seinem Arbeitsverzeichnis und
legt sie an, wenn sie fehlt. Adresse, Port und Dateiname sind im Code fest
vorgegeben. Mit `RUST_LOG=info` erscheint die Startmeldung
`bomscan server listening on 0.0.0.0:3000`.

### Port 3000 ist belegt

**Symptom:** Der Server endet sofort mit `Error: Address already in use` und
einer Fehlernummer des Betriebssystems.

**Ursache:** Ein anderer Prozess (oder ein zweiter `bomscan-server`) belegt den
TCP-Port 3000.

**Abhilfe:**

1. Den Prozess ermitteln, der den Port belegt:

   ```bash
   ss -ltnp 'sport = :3000'
   ```

2. Diesen Prozess stoppen oder auf einen anderen Port verlegen.

3. `bomscan-server` erneut starten.

Der Port ist fest vorgegeben. Um die API auf einem anderen Port anzubieten,
einen Reverse Proxy oder eine Port-Zuordnung des Containers vorschalten.

### Die Datenbankdatei lässt sich nicht öffnen

**Symptom:** Der Server endet sofort mit einer `Error:`-Meldung von SQLite, zum
Beispiel `unable to open database file` oder
`attempt to write a readonly database`.

**Ursache:** Der Dienstbenutzer darf nicht in das Arbeitsverzeichnis oder in
`bomscan-server.db` schreiben. SQLite legt außerdem Journal-Dateien neben der
Datenbankdatei an, daher muss das Verzeichnis beschreibbar sein.

**Abhilfe:**

1. Das Arbeitsverzeichnis des Dienstes ermitteln. Bei einem systemd-Dienst
   `WorkingDirectory=` lesen:

   ```bash
   systemctl show -p WorkingDirectory bomscan-server.service
   ```

2. Eigentümer und Berechtigungen prüfen:

   ```bash
   ls -ld /var/lib/bomscan /var/lib/bomscan/bomscan-server.db
   ```

3. Verzeichnis und Datei dem Dienstbenutzer übergeben.

4. Verwendet der Host SELinux, nach AVC-Ablehnungen suchen (siehe
   [Mandatory Access Control und Syscall-Filterung](#mandatory-access-control-und-syscall-filterung)).

5. Den Server erneut starten.

In diesem Beispiel ist `/var/lib/bomscan` das Arbeitsverzeichnis und
`bomscan-server.service` der Name der Unit. Die Werte der eigenen Installation
verwenden.

> **HINWEIS:** Den Server nicht versehentlich aus einem anderen Verzeichnis
> starten. Der Server legt dann eine neue, leere `bomscan-server.db` an, und
> Konten und Scans scheinen verloren. Sie stehen weiterhin in der alten Datei.

### Eine Anfrage blockiert alle späteren Anfragen

**Symptom:** Nach einer fehlgeschlagenen Anfrage schließt der Server die
Verbindung jeder späteren Anfrage an eine Datenbankroute ohne Antwort. `/health`
antwortet weiterhin `ok`.

**Ursache:** Der Server verwendet eine SQLite-Verbindung hinter einer Sperre.
Bricht ein Request-Handler unerwartet ab, während er die Sperre hält, ist die
Sperre für alle späteren Anfragen unbrauchbar.

**Abhilfe:**

1. Im Serverprotokoll den ersten Fehler suchen (siehe
   [Das systemd-Journal lesen](#das-systemd-journal-lesen)).
2. Den Server neu starten.
3. Den ersten Fehler zusammen mit der auslösenden Anfrage melden.

### Referenz der HTTP-Statuscodes

| Status | Körper                                     | Ursache                                                     | Abhilfe                                                                           |
| ------ | ------------------------------------------ | ----------------------------------------------------------- | --------------------------------------------------------------------------------- |
| 400    | `{"error":"invalid email"}`                | `email` ist leer oder enthält kein `@`                      | Eine gültige Adresse senden.                                                      |
| 400    | `{"error":"email already registered"}`     | Für die Adresse existiert ein Konto                         | Den vorhandenen Schlüssel verwenden. Der Server zeigt einen Schlüssel nur einmal. |
| 400    | Klartext                                   | Der Körper ist kein gültiges JSON                           | Prüfen, dass der Körper gültiges JSON ist.                                        |
| 401    | `{"error":"missing Authorization header"}` | Kein Header `Authorization`                                 | `Authorization: Bearer <api_key>` senden.                                         |
| 401    | `{"error":"invalid Authorization format"}` | Der Header beginnt nicht mit `Bearer` und einem Leerzeichen | `Authorization: Bearer <api_key>` senden.                                         |
| 401    | `{"error":"invalid or revoked API key"}`   | Der Schlüssel ist unbekannt oder widerrufen                 | Einen gültigen Schlüssel verwenden.                                               |
| 401    | JSON-Fehler                                | Unbekannter Pfad, ohne gültigen Schlüssel gesendet          | Einen gültigen Schlüssel senden, dann den Pfad prüfen.                            |
| 404    | leer                                       | Unbekannter Pfad, mit gültigem Schlüssel gesendet           | Prüfen, dass der Pfad mit `/api/v1/` beginnt und richtig geschrieben ist.         |
| 404    | `{"error":"scan <id> not found"}`          | Der Scan existiert nicht oder gehört einem anderen Konto    | Eine ID aus `GET /api/v1/scans` desselben Kontos verwenden.                       |
| 405    | leer, Header `Allow`                       | Der Pfad ist bekannt, die Methode nicht                     | Eine Methode aus dem Header `Allow` verwenden.                                    |
| 413    | Klartext                                   | Der Körper ist größer als 2 MiB                             | Den Körper verkleinern. Bei `--sync` das SBOM aufteilen.                          |
| 415    | Klartext                                   | `Content-Type` ist nicht `application/json`                 | `Content-Type: application/json` senden.                                          |
| 422    | Klartext                                   | Gültiges JSON mit fehlendem oder falschem Feld              | Die Felder senden, die der Endpunkt verlangt (siehe `REFERENCE.md`).              |
| 500    | `{"error":"<message>"}`                    | Ein Datenbankfehler                                         | Das Serverprotokoll lesen. Die Datenbankdatei prüfen.                             |

Die vollständige API-Beschreibung steht in [REFERENCE.md](../REFERENCE.md).

## Fehler bei der Ausgabe

### Der Bericht endet mit `Broken pipe`

**Symptom:** `bomscan scan` bricht mit `Error: Broken pipe (os error 32)` und
Exit-Code 1 ab. Der Bericht ist unvollständig.

**Ursache:** Das Programm, das die Ausgabe liest, hat sie geschlossen, bevor
bomscan mit dem Schreiben fertig war, zum Beispiel `head`, ein vorzeitig
beendetes `less` oder ein CI-Schritt, der nicht mehr liest. bomscan 0.3.8 und
älter brach in diesem Fall mit einer Panik (`failed printing to stdout`) und
Exit-Code 101 ab.

**Abhilfe:**

1. Den Bericht in eine Datei schreiben und die Datei lesen:

   ```bash
   bomscan scan sbom.json --format json > report.json
   ```

2. Muss eine Pipeline den Exit-Code auswerten, nicht danach entscheiden, wenn
   die Standardfehlerausgabe `Broken pipe` zeigt: Das Scan-Ergebnis ist nicht
   vollständig.

## Fehler bei der Projekteinrichtung

### `bomscan init` verweigert das Schreiben einer Datei

**Symptom:** `Error: <path> already exists. Use --force to overwrite.` Der
Exit-Code ist 1.

**Ursache:** `bomscan init` ersetzt keine vorhandene Datei, zum Beispiel
`bomscan.toml` oder die CI-Workflow-Datei.

**Abhilfe:**

1. Die vorhandene Datei mit der Datei vergleichen, die `init` erzeugt.

2. Die vorhandene Datei behalten oder den Befehl mit `--force` erneut ausführen:

   ```bash
   bomscan init --force
   ```

> **HINWEIS:** `--force` ersetzt die vorhandenen Dateien. Eigene Änderungen in
> diesen Dateien gehen verloren. Die Dateien vor `--force` in die
> Versionsverwaltung committen.

## Diagnose auf Linux-Host-Ebene

Zur Fehlersuche auf Host-Ebene bei CPU, Speicher, Datenträger, Netzwerk, systemd
und Kernel siehe [Trouble Shooting Linux](Trouble_Shooting_Linux.md).

## Das systemd-Journal lesen

Zum Abfragen von Dienst-, Kernel- und Boot-Protokollen — Prioritätsfilter,
Feldabgleiche, Aufbewahrung — siehe
[Operations & Security Guide journalctl](Operations_&_Security_Guide_journalctl.md).

## Probleme beim SSH-Zugang

Für Probleme mit Verbindung, Authentifizierung, Autorisierung, Weiterleitung und
Härtung — einschließlich der Wege aus einer Aussperrung — siehe
[Operations & Security Guide ssh](Operations_&_Security_Guide_ssh.md).

## Mandatory Access Control und Syscall-Filterung

Für labelbasierte MAC — Kontexte, Booleans, Port-Labels, AVC-Ablehnungen — siehe
[Operations & Security Guide SELinux](Operations_&_Security_Guide_SELinux.md).
Für Syscall-Filterung — Allow-Listen, die ENOSYS-Regel, Container- und
systemd-Profile — siehe
[Operations & Security Guide seccomp](Operations_&_Security_Guide_seccomp.md).

## Protokollrotation

Für Rotationsrichtlinie, Statusdateien und Sperren siehe
[Operations & Security Guide logrotate](Operations_&_Security_Guide_logrotate.md).

## Referenzen

Spezifikationen und Dienste:

- [SPDX-2.3-Spezifikation](https://spdx.github.io/spdx-spec/v2.3/)
- [Überblick über die CycloneDX-Spezifikation](https://cyclonedx.org/specification/overview/)
- [Dokumentation der OSV.dev-API](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Beantragung eines NVD-API-Schlüssels](https://nvd.nist.gov/developers/request-an-api-key)
- [CISA-Katalog bekannter ausgenutzter Schwachstellen (KEV)](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: Benennungsspezifikation CPE 2.3](https://csrc.nist.gov/pubs/ir/7695/final)
- [Spezifikation der Package URL (PURL)](https://github.com/package-url/purl-spec)
- [OWASP-Spickzettel zur Abwehr externer XML-Entitäten](https://cheatsheetseries.owasp.org/cheatsheets/XML_External_Entity_Prevention_Cheat_Sheet.html)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Bibliotheken und Werkzeuge:

- [tracing-subscriber `EnvFilter` (Syntax von `RUST_LOG`)](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
- [axum `DefaultBodyLimit` (Grenze von 2 MiB für den Anfragekörper)](https://docs.rs/axum/latest/axum/extract/struct.DefaultBodyLimit.html)
- [Ergebnis- und Fehlercodes von SQLite](https://www.sqlite.org/rescode.html)
- [curl-Handbuch](https://curl.se/docs/manpage.html)
- [Handbuchseite ss(8)](https://man7.org/linux/man-pages/man8/ss.8.html)
- [systemctl-Handbuch](https://www.freedesktop.org/software/systemd/man/latest/systemctl.html)
- [GNU coreutils: SHA-2-Werkzeuge (`sha256sum`)](https://www.gnu.org/software/coreutils/manual/html_node/sha2-utilities.html)
- [GNU coreutils: Aufruf von `ls`](https://www.gnu.org/software/coreutils/manual/html_node/ls-invocation.html)
- [GNU-grep-Handbuch](https://www.gnu.org/software/grep/manual/grep.html)
- [Handbuchseite file(1)](https://man7.org/linux/man-pages/man1/file.1.html)

Verwandte Dokumente in diesem Repository:

- [bomscan-Referenz: Befehle, Optionen und HTTP-API](../REFERENCE.md)
- [Benutzerhandbuch](User_Guide.md)
- [Administratorhandbuch](Administrator_Guide.md)
- [arc42 Abschnitt 11: Risiken und technische Schulden](arc42/en/11-risks-and-technical-debt.md)
- [Trouble Shooting Linux](Trouble_Shooting_Linux.md)
