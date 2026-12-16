# ShieldBOM-Benutzerhandbuch

[English](User_Guide.md) | Deutsch | [Français](User_Guide.fr.md) |
[Español](User_Guide.es.md) | [Italiano](User_Guide.it.md)

Dieses Handbuch zeigt, wie eine SBOM mit dem Befehl `shieldbom` gescannt wird
und wie die Ergebnisse zu lesen sind. Es zeigt außerdem, wie der Exit-Code eine
CI-Pipeline anhält und wie Scans an einen `shieldbom-server` gesendet werden.
Das Handbuch gilt für ShieldBOM 0.3.5.

Jede Option, jeden Standardwert und jedes API-Feld beschreibt die
[Referenz](../REFERENCE.md). Installation und Betrieb des Servers beschreibt das
[Administratorhandbuch](Administrator_Guide.de.md). Die Ursache eines Fehlers
hilft das [Handbuch zur Fehlerbehebung](Troubleshooting_Guide.de.md) zu finden.

## Was ShieldBOM prüft

ShieldBOM liest eine Software-Stückliste (SBOM) und führt für jede Komponente
zwei Prüfungen aus:

- **Schwachstellen.** ShieldBOM vergleicht den Namen, die Version, die Paket-URL
  (PURL) und die CPE der Komponente mit öffentlichen Schwachstellendaten.
- **Lizenzen.** ShieldBOM findet Copyleft-Lizenzen, fehlende Lizenzen und
  Lizenzbezeichner, die es nicht kennt.

ShieldBOM ändert die SBOM-Datei nicht. Die Ergebnisse gehen an die
Standardausgabe. Fortschrittsmeldungen, Warnungen und Hinweise gehen an die
Standardfehlerausgabe.

### Unterstützte SBOM-Formate

| Format    | Versionen          | Erkannte Dateiendungen   |
| --------- | ------------------ | ------------------------ |
| SPDX      | 2.3 (JSON)         | `.spdx.json`             |
| SPDX      | 2.3 (Tag-Value)    | `.spdx`, `.spdx.tv`      |
| CycloneDX | 1.4 bis 1.7 (JSON) | `.cdx.json`, `.bom.json` |
| CycloneDX | 1.4 bis 1.7 (XML)  | `.cdx.xml`, `.bom.xml`   |

Hat der Dateiname eine andere Endung, untersucht ShieldBOM den Inhalt. Eine
JSON-Datei mit `spdxVersion` ist SPDX. Eine JSON-Datei mit `bomFormat` ist
CycloneDX. Eine Datei, die mit `SPDXVersion:` beginnt, ist SPDX Tag-Value. Eine
XML-Datei, die `cyclonedx` enthält, ist CycloneDX XML.

ShieldBOM akzeptiert Dateien bis 50 MiB und bis 100.000 Komponenten. Die
CycloneDX-Felder, die ShieldBOM liest, nennt die [README](../README.md).

### Schwachstellenquellen

| Quelle   | Wann ShieldBOM sie nutzt                                                   |
| -------- | -------------------------------------------------------------------------- |
| OSV.dev  | Für jede Komponente mit einem PURL-Typ, den OSV.dev abdeckt                |
| NVD      | Für Komponenten ohne eine solche PURL und mit `--nvd` für alle             |
| CISA KEV | Für jeden Online-Scan, um bekannte ausgenutzte Schwachstellen zu markieren |

Ein Online-Scan braucht eine Netzwerkverbindung zu diesen Diensten. Ein
Offline-Scan nutzt nur eine lokale Kopie der Schwachstellendaten. Der
Offline-Scan nutzt den CISA-KEV-Katalog nicht.

## Voraussetzungen

- Ein installierter Befehl `shieldbom`. Die [README](../README.md) beschreibt
  die Installation.
- Eine SBOM-Datei in einem der unterstützten Formate.
- Für einen Online-Scan: eine Netzwerkverbindung zu OSV.dev, zur NVD und zum
  CISA-KEV-Katalog.

## Installierte Version prüfen

1. Version anzeigen:

   ```bash
   shieldbom version
   ```

   Die Ausgabe ähnelt:

   ```text
   shieldbom 0.3.5
   ```

## SBOM-Datei validieren

Eine Datei vor dem Scan validieren. Die Validierung liest die Datei und zählt
die Komponenten. Sie sucht nicht nach Schwachstellen.

1. SPDX-Beispieldatei validieren:

   ```bash
   shieldbom validate examples/smart-gateway-firmware.spdx.json
   ```

   Die Ausgabe lautet:

   ```text
   Valid SPDX 2.3 (JSON) with 9 components
   ```

2. Beginnt die Ausgabe mit `Validation failed:`, wird das Format nicht
   unterstützt oder die Datei ist fehlerhaft. Die SBOM-Datei korrigieren. Danach
   Schritt 1 wiederholen.

Der Exit-Code ist 0 für eine gültige Datei und 2 für eine ungültige Datei.

## Beispiel-SBOM-Dateien scannen

Das Verzeichnis `examples/` enthält ein Firmware-Produkt in zwei Formaten. Die
[README der Beispiele](../examples/README.md) beschreibt die Komponenten.

1. SPDX-Beispiel scannen:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json
   ```

2. CycloneDX-Beispiel scannen:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json
   ```

3. Die Tabelle in der Ausgabe lesen. Der Abschnitt «Scanergebnisse lesen» in
   diesem Handbuch erklärt die Tabelle.

Die Beispiele enthalten eine BusyBox-Komponente mit der Lizenz `GPL-2.0-only`.
Daher zeigt jeder Scan der Beispiele ein Lizenzproblem. Ein vollständiger Scan
der Beispiele ergibt Exit-Code 1.

## Eigene SBOM-Datei scannen

1. Datei scannen:

   ```bash
   shieldbom scan your-product.spdx.json
   ```

2. Die Zeilen auf der Standardfehlerausgabe lesen. Die erste Zeile nennt die
   Anzahl der Komponenten und das erkannte Format:

   ```text
   Parsed 9 components from "your-product.spdx.json" (SPDX 2.3 (JSON))
   ```

3. Die Ergebnisse auf der Standardausgabe lesen.

4. Exit-Code prüfen:

   ```bash
   echo $?
   ```

Um die NVD für alle Komponenten abzufragen, `--nvd` hinzufügen. Die NVD begrenzt
die Anfragerate. Daher ist ein Scan mit `--nvd` langsamer. Für ein höheres
Ratenlimit vor dem Scan einen NVD-API-Schlüssel in der Umgebungsvariablen
`SHIELDBOM_NVD_API_KEY` setzen.

## Ausgabeformat wählen

Mit `--format` (Kurzform `-f`) das Format der Ergebnisse wählen. Das
Standardformat ist `table`.

| Format  | Inhalt                                       | Verwendung               |
| ------- | -------------------------------------------- | ------------------------ |
| `table` | Texttabelle für ein Terminal                 | Manuelle Prüfung         |
| `json`  | Der vollständige Analysebericht als JSON     | Skripte, Server-Upload   |
| `sarif` | SARIF 2.1.0                                  | Code-Scanning-Werkzeuge  |
| `html`  | HTML-Bericht                                 | Prüfung im Webbrowser    |
| `cra`   | HTML-Bericht für den EU Cyber Resilience Act | Technische Dokumentation |

Alle Formate schreiben auf die Standardausgabe. Um einen Bericht aufzubewahren,
die Standardausgabe in eine Datei umleiten.

1. JSON-Bericht schreiben:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format json > report.json
   ```

2. HTML-Bericht schreiben:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format html > report.html
   ```

3. `report.html` in einem Webbrowser öffnen.

### CRA-Bericht erstellen

Das Format `cra` braucht die Identifikation des Produkts und des Herstellers.

1. CRA-Bericht mit den Produktdaten schreiben:

   ```bash
   shieldbom scan sbom.spdx.json --format cra --product-name "Smart Gateway" --product-version "2.4.1" --manufacturer "Example Manufacturer" --support-period "5 years from 2026-01-01" --update-mechanism "Signed OTA over HTTPS" > cra-report.html
   ```

2. Die Standardfehlerausgabe lesen. Fehlt ein Wert, zeigt ShieldBOM diese
   Warnung:

   ```text
   Warning: incomplete product identification (--product-name, --product-version, --manufacturer missing). The CRA report will contain placeholders and is marked as not suitable for compliance use.
   ```

3. Erscheint die Warnung, die fehlenden Optionen hinzufügen. Danach Schritt 1
   wiederholen.

> **HINWEIS:** Der CRA-Bericht bescheinigt keine Konformität mit dem EU Cyber
> Resilience Act. Die Verantwortung für Compliance-Entscheidungen liegt beim
> Anwender.

### Status-Badge schreiben

1. `--badge` und einen Pfad für die SVG-Datei hinzufügen:

   ```bash
   shieldbom scan sbom.cdx.json --badge shieldbom-badge.svg
   ```

2. Das README-Snippet kopieren, das ShieldBOM auf die Standardfehlerausgabe
   schreibt.

## Scanergebnisse lesen

Das Format `table` hat diese Teile:

- Einen Kopf mit der Datei, dem erkannten Format und der Anzahl der Komponenten.
- Eine Zusammenfassungszeile mit der Anzahl der kritischen, hohen, mittleren und
  niedrigen Befunde.
- Den Abschnitt `Vulnerabilities`. Jede Zeile zeigt den Schweregrad, die
  Schwachstellen-ID, die Komponente und die Version. Die folgenden Zeilen zeigen
  eine Kurzbeschreibung und, falls vorhanden, die Daten aus der Tabelle unten.
- Den Abschnitt `License Issues`. Jede Zeile zeigt die Art des Problems, die
  Komponente, die Version und eine Beschreibung.
- Die Zeile `No issues found.`, wenn der Scan vollständig ist und keine Befunde
  hat.

ShieldBOM schreibt nach der Tabelle einen Haftungsausschluss auf die
Standardfehlerausgabe.

| Zeile unter einem Befund | Bedeutung                                                                     |
| ------------------------ | ----------------------------------------------------------------------------- |
| `Fix: upgrade to`        | Die erste Version, die die Schwachstelle behebt                               |
| `CISA KEV`               | Die Schwachstelle steht im CISA-Katalog bekannter ausgenutzter Schwachstellen |
| `Unconfirmed:`           | Die NVD-Daten bestätigen nicht, dass diese Version betroffen ist              |

Beispiel eines Lizenzproblems aus den Beispieldateien:

```text
  [Copyleft] busybox @ 1.36.0 - Copyleft license 'GPL-2.0-only' detected - may conflict with proprietary distribution
```

### Schweregrade

ShieldBOM verwendet diese Schweregrade: `CRITICAL`, `HIGH`, `MEDIUM`, `LOW`,
`NONE` und `UNKNOWN`. Ein Befund hat den Grad `UNKNOWN`, wenn die Quelle keinen
Schweregrad angibt. Die Zusammenfassungszeile zählt `UNKNOWN`-Befunde nicht.

### Warnungen und Hinweise auf der Standardfehlerausgabe

Nach jedem Scan die Standardfehlerausgabe lesen. Diese Meldungen zeigen an, dass
ein Ergebnis unvollständig ist:

| Meldung beginnt mit            | Bedeutung                                                            |
| ------------------------------ | -------------------------------------------------------------------- |
| `Warning: SCAN INCOMPLETE`     | Eine oder mehrere Abfragen sind fehlgeschlagen. Der Exit-Code ist 2. |
| `Note: ... Debian/Ubuntu`      | Für einige Debian- oder Ubuntu-Pakete fehlen Daten zum Quellpaket.   |
| `Note: offline scan.`          | Nur die lokalen Daten wurden genutzt. CISA KEV wurde nicht geprüft.  |
| `Warning: No components found` | Die SBOM hat keine Komponenten. Der Exit-Code ist 2.                 |

Ein Ergebnis ohne Befunde beweist nicht, dass eine Komponente keine
Schwachstellen hat.

## Lizenzprobleme

ShieldBOM meldet drei Arten von Lizenzproblemen:

| Typ in JSON        | Typ in der Tabelle | Ursache                                           |
| ------------------ | ------------------ | ------------------------------------------------- |
| `CopyleftDetected` | `Copyleft`         | Eine Copyleft-Lizenz, zum Beispiel `GPL-2.0-only` |
| `MissingLicense`   | `Missing License`  | Die Komponente hat keine Lizenz                   |
| `UnknownLicense`   | `Unknown License`  | ShieldBOM kennt den Lizenzbezeichner nicht        |

ShieldBOM ignoriert `LicenseRef-`-Bezeichner, `NOASSERTION` und `NONE`. Eine
Copyleft-Lizenz ist kein Fehler. Sie kann mit dem Vertrieb proprietärer Software
kollidieren. Jeden Copyleft-Befund mit der Rechtsabteilung prüfen.

Jedes Lizenzproblem setzt den Exit-Code auf 1. Die Option `--severity` ändert
dieses Verhalten nicht.

## Scannen ohne Netzwerkverbindung

Ein Offline-Scan nutzt eine lokale Schwachstellendatenbank in
`~/.shieldbom/vuln.db`. Der Befehl `db update` füllt diese Datenbank aus OSV.dev
für eine feste Liste von Paketen. Daher findet ein Offline-Scan weniger
Schwachstellen als ein Online-Scan.

### Lokale Datenbank vorbereiten

Diese Schritte auf einem Computer mit Netzwerkverbindung ausführen.

1. Schwachstellendaten herunterladen:

   ```bash
   shieldbom db update
   ```

2. Status der Datenbank anzeigen:

   ```bash
   shieldbom db info
   ```

3. Sicherstellen, dass die Zeile `Last updated:` das aktuelle Datum zeigt.

### Datenbank auf einen Computer ohne Netzwerkverbindung übertragen

1. Auf dem verbundenen Computer die Datenbank exportieren:

   ```bash
   shieldbom db export vuln-db.sqlite
   ```

2. `vuln-db.sqlite` auf den Computer ohne Netzwerkverbindung kopieren.

3. Auf diesem Computer die Datei importieren:

   > **HINWEIS:** Der Import ersetzt die lokale Datenbank in
   > `~/.shieldbom/vuln.db`. Muss die aktuelle Datenbank erhalten bleiben, sie
   > zuerst exportieren.

   ```bash
   shieldbom db import vuln-db.sqlite
   ```

4. Sicherstellen, dass die Ausgabe `Database imported successfully.` zeigt.

### Offline-Scan ausführen

1. Datei im Offline-Modus scannen:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json --offline
   ```

2. Die Warnungen zum Alter der Datenbank lesen:

   | Alter der Datenbank | Ergebnis                                    |
   | ------------------- | ------------------------------------------- |
   | Weniger als 7 Tage  | Keine Meldung                               |
   | 7 bis 29 Tage       | Eine Warnung. Der Scan läuft weiter.        |
   | 30 Tage oder mehr   | Ein Fehler. Der Scan endet mit Exit-Code 2. |

3. Ist die Datenbank 30 Tage alt oder älter, die Datenbank aktualisieren. Ist
   keine Aktualisierung möglich, `--allow-stale` zum Befehl hinzufügen.

Fehlt die lokale Datenbank, endet der Offline-Scan mit dieser Meldung:

```text
Error: Database error: Local vulnerability database not found at /home/user/.shieldbom/vuln.db. Run 'shieldbom db update' first.
```

## Exit-Code in einer CI-Pipeline nutzen

Der Befehl `scan` liefert einen dieser Exit-Codes:

| Exit-Code | Bedeutung                                                                                 |
| --------- | ----------------------------------------------------------------------------------------- |
| 0         | Der Scan ist vollständig. Kein Befund liegt auf oder über dem Schwellenwert.              |
| 1         | Eine Schwachstelle liegt auf oder über dem Schwellenwert, oder es gibt ein Lizenzproblem. |
| 2         | Die Eingabe ist ungültig, oder der Scan ist unvollständig.                                |

Exit-Code 2 hat Vorrang vor Exit-Code 1. Ein unvollständiger Scan liefert
Exit-Code 2, auch wenn der Scan Schwachstellen gefunden hat.

Einige andere Fehler liefern ebenfalls Exit-Code 1. Beispiele sind eine fehlende
lokale Datenbank im Offline-Modus und ein fehlgeschlagener Upload mit `--sync`.
Die Ursache steht auf der Standardfehlerausgabe.

### Schwellenwert für den Schweregrad setzen

Die Option `--severity` setzt den Schwellenwert für den Exit-Code. Die Werte
sind `critical`, `high`, `medium`, `low` und `none`. Der Standardwert ist
`medium`.

Der Schwellenwert filtert den Bericht nicht. Der Bericht zeigt immer alle
Befunde. Ein Befund mit dem Grad `UNKNOWN` liegt immer auf oder über dem
Schwellenwert.

1. Pipeline nur bei hohen und kritischen Befunden anhalten:

   ```bash
   shieldbom scan sbom.cdx.json --severity high
   ```

### ShieldBOM zu einer CI-Pipeline hinzufügen

Der Befehl `init` schreibt eine CI-Konfiguration und eine Datei `shieldbom.toml`
in das aktuelle Verzeichnis.

1. In das Wurzelverzeichnis des Projekts wechseln.

2. GitHub-Actions-Workflow erstellen:

   ```bash
   shieldbom init --ci github
   ```

   Der Befehl schreibt `.github/workflows/shieldbom.yml` und `shieldbom.toml`.

3. Für GitLab CI stattdessen `--ci gitlab` verwenden. Der Befehl schreibt
   `gitlab-shieldbom.yml`. Den Job aus dieser Datei in `.gitlab-ci.yml`
   kopieren.

4. Die Workflow-Datei öffnen. `sbom.cdx.json` in den Pfad der eigenen SBOM
   ändern.

5. Die Dateien committen und pushen.

Existiert eine Datei bereits, bricht `init` mit einem Fehler ab. Um die Datei zu
ersetzen, `--force` hinzufügen.

> **HINWEIS:** In ShieldBOM 0.3.5 liest der Befehl `scan` die Datei
> `shieldbom.toml` nicht. Die Optionen auf der Befehlszeile angeben.

## Server-API nutzen

Ein `shieldbom-server` speichert Scanergebnisse für jedes Konto. Der Server
lauscht auf Port 3000 und verwendet unverschlüsseltes HTTP. In den Beispielen
lautet die Server-URL `http://localhost:3000`. Die URL verwenden, die die
Administration vorgibt.

Alle Anfrage- und Antwortkörper sind JSON. Eine Fehlerantwort hat ein Feld,
`error`, zum Beispiel `{"error":"invalid email"}`.

### API-Schlüssel erhalten

1. Ein Konto mit der eigenen E-Mail-Adresse registrieren:

   ```bash
   curl -s -X POST http://localhost:3000/api/v1/auth/register -H 'Content-Type: application/json' -d '{"email":"user@example.com"}'
   ```

2. Die Antwort lesen. Die Antwort ähnelt:

   ```json
   {"account_id":"acc_a05d7e0f-a029-40c0-b416-f177fb735a83","email":"user@example.com","api_key":"sk_live_...","key_prefix":"sk_live_98273a9","plan":"free"}
   ```

3. Den Wert von `api_key` in einem Secret-Speicher ablegen.

   > **HINWEIS:** Der Server zeigt den API-Schlüssel nur einmal. Der Server
   > speichert nur einen Hash des Schlüssels. Ein verlorener Schlüssel lässt
   > sich nicht wiederherstellen.

4. Den Schlüssel in der Umgebung der Shell setzen:

   ```bash
   export SHIELDBOM_API_KEY='sk_live_...'
   ```

Jede E-Mail-Adresse lässt sich nur einmal registrieren. Eine zweite
Registrierung liefert HTTP 400 mit `email already registered`.

### Scan mit dem Befehl shieldbom senden

1. URL des Servers setzen:

   ```bash
   export SHIELDBOM_SERVER_URL=http://localhost:3000
   ```

2. Datei scannen und das Ergebnis senden:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json --sync
   ```

3. Sicherstellen, dass die Standardfehlerausgabe eine Zeile ähnlich dieser
   zeigt:

   ```text
   Scan uploaded successfully (id: a7df5326-a05e-4ef7-9e93-b4be9263497e, components: 9, vulns: 24)
   ```

> **HINWEIS:** Ohne `SHIELDBOM_SERVER_URL` oder `--server` sendet `--sync` das
> Ergebnis an `https://api.shieldbom.com`.

### Scan mit curl senden

1. Scanergebnis als JSON schreiben:

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format json > report.json
   ```

2. Datei an den Server senden:

   ```bash
   curl -s -X POST http://localhost:3000/api/v1/scans -H "Authorization: Bearer $SHIELDBOM_API_KEY" -H 'Content-Type: application/json' --data-binary @report.json
   ```

3. Die Antwort lesen. Das Feld `id` identifiziert den Scan auf dem Server.

### Eigene Scans auflisten

Der Server zeigt nur die Scans des eigenen Kontos. Der neueste Scan steht
zuerst.

1. Erste Seite der Scans abrufen:

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" 'http://localhost:3000/api/v1/scans'
   ```

2. Nächste Seite abrufen. `offset` auf die Anzahl der bereits abgerufenen Scans
   setzen:

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" 'http://localhost:3000/api/v1/scans?limit=20&offset=20'
   ```

3. Schritt 2 mit größerem `offset` wiederholen, bis die Antwort `[]` lautet.

| Parameter | Standard | Zulässige Werte                                                         |
| --------- | -------- | ----------------------------------------------------------------------- |
| `limit`   | 20       | 1 bis 100. Ein kleinerer Wert wird zu 1. Ein größerer Wert wird zu 100. |
| `offset`  | 0        | 0 oder mehr. Ein negativer Wert wird zu 0.                              |

Jeder Eintrag der Liste enthält die Zählwerte des Scans: `total_components`,
`total_vulns`, `critical_count`, `high_count`, `medium_count`, `low_count` und
`license_issues`.

### Einen Scan abrufen

1. Scan über seine ID abrufen:

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" http://localhost:3000/api/v1/scans/a7df5326-a05e-4ef7-9e93-b4be9263497e
   ```

2. Das Feld `report` lesen. Dieses Feld enthält den vollständigen
   Analysebericht.

Existiert der Scan im eigenen Konto nicht, liefert der Server HTTP 404.

### API-Fehler

| HTTP-Status | Wert von `error`               | Ursache                                              |
| ----------- | ------------------------------ | ---------------------------------------------------- |
| 400         | `invalid email`                | Die E-Mail-Adresse ist leer oder enthält kein `@`    |
| 400         | `email already registered`     | Für diese E-Mail-Adresse existiert bereits ein Konto |
| 401         | `missing Authorization header` | Die Anfrage hat keinen Header `Authorization`        |
| 401         | `invalid Authorization format` | Der Header beginnt nicht mit `Bearer`                |
| 401         | `invalid or revoked API key`   | Der Server kennt den API-Schlüssel nicht             |
| 404         | `scan <id> not found`          | Die Scan-ID existiert im eigenen Konto nicht         |

Ist der Körper von `POST /api/v1/scans` kein ShieldBOM-JSON-Bericht, liefert der
Server HTTP 422 mit einer Klartextmeldung.

## Verwandte Dokumente

- [Referenz](../REFERENCE.md): alle Befehle, Optionen, Umgebungsvariablen und
  API-Felder.
- [README](../README.md): Installation und Produktüberblick.
- [README der Beispiele](../examples/README.md): die Beispiel-SBOM-Dateien.
- [Administratorhandbuch](Administrator_Guide.de.md): `shieldbom-server`
  installieren und betreiben.
- [Handbuch zur Fehlerbehebung](Troubleshooting_Guide.de.md): Ursachen und
  Behebung von Fehlern.

## Referenzen

Spezifikationen und Dienste:

- [SPDX-2.3-Spezifikation](https://spdx.github.io/spdx-spec/v2.3/)
- [Übersicht der CycloneDX-Spezifikation](https://cyclonedx.org/specification/overview/)
- [OSV-Schema](https://ossf.github.io/osv-schema/)
- [Dokumentation der OSV.dev-API](https://google.github.io/osv.dev/api/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [CISA-Katalog Known Exploited Vulnerabilities](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: Namensspezifikation CPE 2.3](https://csrc.nist.gov/pubs/ir/7695/final)
- [Package-URL-Spezifikation (PURL)](https://github.com/package-url/purl-spec)
- [OASIS-Spezifikation SARIF 2.1.0](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)
- [Verordnung (EU) 2024/2847, Cyber Resilience Act](https://eur-lex.europa.eu/eli/reg/2024/2847/oj)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Werkzeuge:

- [curl-Handbuch](https://curl.se/docs/manpage.html)

Verwandte Dokumente in diesem Repository:

- [ShieldBOM-Referenz: Befehle, Optionen und HTTP-API](../REFERENCE.md)
- [Administratorhandbuch](Administrator_Guide.de.md)
- [Handbuch zur Fehlerbehebung](Troubleshooting_Guide.de.md)
- [Entwicklerhandbuch](Developer_Guide.de.md)
- [arc42-Architekturdokumentation](arc42/en/)
