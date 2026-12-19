# bomscan

[English](README.md) · [Deutsch](LIESMICH.md) · [Français](LISEZMOI.md) ·
[Español](LEEME.md) · [Italiano](LEGGIMI.md)

bomscan ist ein Kommandozeilen-Scanner für Schwachstellen in SBOMs und ein
Lizenzprüfer für Teams, die Embedded- und IoT-Software ausliefern.

[![CI](https://github.com/Pierre-Gronau-ndaal/shieldbom/actions/workflows/ci.yml/badge.svg)](https://github.com/Pierre-Gronau-ndaal/shieldbom/actions/workflows/ci.yml)
[![Lizenz](https://img.shields.io/github/license/Pierre-Gronau-ndaal/shieldbom)](https://github.com/Pierre-Gronau-ndaal/shieldbom/blob/master/LICENSE)

![bomscan-Demo: ein Scan einer Beispiel-SBOM im Terminal](assets/demo.gif)

bomscan liest SBOM-Dateien (SPDX, CycloneDX), gleicht die Komponenten mit
bekannten Schwachstellen ab und erkennt Lizenzkonflikte. Das Werkzeug ist ein
einzelnes Binärprogramm. Es richtet sich an Embedded- und IoT-Teams, die mit
C/C++-Lieferketten, cross-kompilierten Abhängigkeiten und abgeschotteten
Build-Umgebungen arbeiten.

Dieses Repository ist ein Fork von
[kazu11max17/shieldbom](https://github.com/kazu11max17/shieldbom) von Kazuma
Koga. Das Upstream-Projekt heißt ShieldBOM; dieser Fork heißt bomscan.

## Funktionen

- **SBOM-Parsing**: SPDX 2.3 (JSON, Tag-Value) und CycloneDX 1.4 bis 1.7 (JSON,
  XML).
- **Schwachstellenabgleich**: OSV.dev über PURL, NVD über CPE oder Stichwort,
  mit CVSS-Schweregrad und dem CISA-KEV-Katalog. Bei Online-Scans wird eine
  fehlgeschlagene oder unmögliche Abfrage als solche gemeldet, nie als „keine
  Schwachstellen“.
- **Erkennung von Lizenzkonflikten**: meldet bekannte unverträgliche
  Kombinationen, zum Beispiel GPL-3.0 zusammen mit proprietärem Code.
- **Ausgabeformate**: Terminaltabelle, JSON, SARIF 2.1.0, HTML und ein Bericht
  zur Bereitschaft für den EU CRA.
- **Offline-Modus**: scannt gegen einen lokalen Datenbank-Snapshot. Ein
  Offline-Scan deckt weniger ab als ein Online-Scan (siehe „Online- und
  Offline-Scans“ unter „Verwendung“).
- **Einzelnes Binärprogramm**: der Release-Workflow baut Archive für Linux,
  macOS und Windows.
- **Exit-Codes für CI**: ein Exit-Code ungleich null lässt den Build
  fehlschlagen, wenn Befunde ab dem Schweregrad-Schwellenwert vorliegen.

### Unterstützte SBOM-Formate

| Standard  | Versionen          | Dateitypen                        |
| --------- | ------------------ | --------------------------------- |
| SPDX      | 2.3                | `.spdx.json`, `.spdx` (Tag-Value) |
| CycloneDX | 1.4, 1.5, 1.6, 1.7 | `.cdx.json`, `.cdx.xml`           |

Aus jeder CycloneDX-Komponente der obersten Ebene liest bomscan Name, Version,
purl, CPE, Lieferant, Lizenzen und (nur bei JSON) Hashes. Verschachtelte
Komponenten und `metadata.component` werden noch nicht gelesen. Andere Felder,
auch die in CycloneDX 1.6 und 1.7 hinzugekommenen, werden ignoriert. In
CycloneDX-XML werden Lizenzausdrücke (`<expression>` und das in 1.7
hinzugekommene `<expression-detailed>`) noch nicht gelesen; so angegebene
Lizenzen gelten als fehlend und werden nicht auf Konflikte geprüft. Eine
CycloneDX-Datei, deren Version fehlt oder nicht in der Tabelle steht, wird
genauso gelesen und als „CycloneDX 1.4“ angezeigt.

### Warum bomscan

Die meisten SCA-Werkzeuge sind für Webanwendungen und Container-Ökosysteme
gebaut. Embedded-Software hat andere Lücken:

- **C/C++-Lieferketten sind schwer sichtbar.** Conan und vcpkg unterstützen
  SBOMs nur eingeschränkt, Hersteller-Binärdateien kommen ohne Metadaten, und
  die meisten Werkzeuge erwarten Abhängigkeitsbäume aus npm, pip oder Maven.
- **Abgeschottete Umgebungen sind häufig.** Build-Server in der Fertigung,
  CI-Systeme in der Automobilbranche und eingestufte Umgebungen können nicht bei
  jedem Build eine Cloud-API abfragen.
- **Kosten sind eine Hürde.** Kommerzielle Werkzeuge mit echter
  Embedded-Abdeckung sind für Großunternehmen bepreist. bomscan ist frei und
  quelloffen.

## Installation

Das primäre Repository ist
[vPierre/ndaal_public_bomscan auf GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan).
[Pierre-Gronau-ndaal/shieldbom auf GitHub](https://github.com/Pierre-Gronau-ndaal/shieldbom)
ist ein Spiegel. Die GitLab-Releases sind die maßgeblichen Releases.

### Von crates.io

Dieser Fork veröffentlicht die CLI auf crates.io als `bomscan` und die
Bibliothek als `bomscan-core`. `cargo install` baut das Binärprogramm aus dem
Quellcode; dafür sind eine Rust-Toolchain und ein C-Compiler nötig:

```bash
cargo install bomscan --locked
```

Das Upstream-Projekt veröffentlicht seine CLI auf crates.io als `shieldbom`.
Dieses Paket wird aus dem Upstream-Repository gebaut, nicht aus diesem Fork;
Version und Inhalt können daher von diesem Branch abweichen.

```bash
cargo install shieldbom --locked
```

`bomscan-server` ist nicht auf crates.io veröffentlicht. Den Server aus dem
Quellcode bauen.

### Vorgefertigte Binärprogramme

Jedes
[GitLab-Release](https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases)
enthält ein rohes Binärprogramm `bomscan-<version>-<target>` für jedes unter
„Kompatibilität“ genannte Ziel, unter Windows mit der Endung `.exe`. Zu jedem
Binärprogramm gehören fünf Prüfsummendateien: `.sha-256`, `.sha-512`,
`.sha3-512`, `.blake3-512` und `.shake256-512`. Die Datei
`bomscan-<version>-SHA256SUMS.txt` listet die SHA-256-Prüfsummen aller
Binärprogramme des Release.

Das Binärprogramm für das eigene Ziel und die Prüfsummenliste herunterladen, das
Binärprogramm prüfen und starten:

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

Unter macOS `shasum -a 256 -c -` statt `sha256sum -c -` verwenden. Nur
fortfahren, wenn die Prüfung `OK` ausgibt. Die Release-Werkzeuge und die
kumulative Prüfsummendatei `release/SHA256SUMS` beschreibt
[release/README.md](release/README.md).

Der GitHub-Spiegel enthält weiterhin den Workflow
`.github/workflows/release.yml`. Er baut tar- und zip-Archive für vier Ziele,
sobald ein Tag `v*` gepusht wird, und veröffentlicht sie ohne Prüfsummen oder
Signaturen. Stattdessen das GitLab-Release verwenden.

### `cargo binstall`

[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) lädt das
vorgefertigte Binärprogramm für das Ziel des Hosts aus dem GitLab-Release. Passt
kein Binärprogramm zum Ziel des Hosts, baut es aus dem Quellcode:

```bash
cargo binstall bomscan
```

`cargo binstall` prüft die Prüfsummendateien nicht. Zum Prüfen des
Binärprogramms die Schritte unter „Vorgefertigte Binärprogramme“ verwenden.

### Aus dem Quellcode bauen

Voraussetzungen:

- Git.
- Eine Rust-Toolchain mit Cargo. CI baut mit der aktuellen stabilen Toolchain;
  der Workspace legt keine minimale unterstützte Rust-Version fest.
- Ein C-Compiler. Das mitgelieferte SQLite und der TLS-Provider `ring`
  kompilieren C-Code.

```bash
git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
cd ndaal_public_bomscan
cargo build --release --locked -p bomscan
./target/release/bomscan --version
```

Das Binärprogramm liegt unter `target/release/bomscan`. Zum Kopieren nach
`$HOME/.cargo/bin` diesen Befehl im selben Verzeichnis ausführen:

```bash
cargo install --locked --path crates/bomscan-cli
```

### Selbstaktualisierung

`bomscan` ab Version 0.3.7 kann sich durch das neueste stabile GitLab-Release
ersetzen. Version 0.3.6 und älter können sich nicht selbst aktualisieren: die
neue Version einmalig mit einer der oben beschriebenen Methoden installieren.

```bash
bomscan --check-update   # report whether a newer release exists, then exit
bomscan --self-update    # download, verify and install it, then exit
```

Beide Optionen handeln, geben eine Zeile aus und beenden das Programm; ein mit
ihnen angegebener Befehl läuft nicht. Nicht zusammen verwenden (Exit-Code 2).

| Exit-Code | Bedeutung                                                                                |
| --------- | ---------------------------------------------------------------------------------------- |
| 0         | Aktuell, Update installiert oder Update-Server nicht erreichbar (nichts wurde geändert). |
| 1         | `--self-update` ist gescheitert; das installierte Programm blieb unverändert.            |
| 3         | `--self-update` ist per Richtlinie abgeschaltet.                                         |
| 10        | `--check-update`: ein neueres Release ist verfügbar.                                     |

Ein Netzwerkfehler lässt `--check-update` nie scheitern: der Befehl meldet, dass
der Update-Server nicht erreichbar war, und endet mit 0.

`--self-update` lädt das Binärprogramm für das Ziel des laufenden Programms
herunter. Nur die unter „Kompatibilität“ genannten Ziele haben ein
Release-Binärprogramm. Ein für ein anderes Ziel gebautes Programm, etwa durch
`cargo install` unter Linux (`-linux-gnu`) oder Windows (`-windows-msvc`), kann
sich nicht selbst aktualisieren und endet mit 1. Stattdessen ein
Release-Binärprogramm installieren oder mit `cargo install bomscan --locked`
aktualisieren.

**Vertrauensmodell.** Der Download ersetzt das Programm erst, wenn sein SHA-256
mit der Zeile für seinen genauen Dateinamen in
`bomscan-<version>-SHA256SUMS.txt` desselben Releases übereinstimmt. Das belegt
Integrität, nicht Authentizität: wer das Release ändern kann, kann auch die
Prüfsummendatei ändern. Das Release ist nicht signiert.

Zum Abschalten, etwa in paketverwalteten oder abgeschotteten Installationen,
`--no-self-update` angeben oder `BOMSCAN_NO_SELF_UPDATE=1` setzen (`1`, `true`,
`yes` und `on` gelten als wahr). `--check-update` bleibt verfügbar. Alle
Update-Optionen stehen in [REFERENCE.md](REFERENCE.md).

## Schnellstart

Die mitgelieferte Beispiel-SBOM prüfen und scannen. Die Befehle nach dem Build
im Wurzelverzeichnis des Repositorys ausführen:

```bash
./target/release/bomscan validate examples/smart-gateway-firmware.spdx.json
./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json
```

Der Scan fragt OSV.dev, NVD und den CISA-KEV-Katalog ab und braucht daher
Netzwerkzugang. Eine Schritt-für-Schritt-Anleitung für den ersten Lauf steht in
[QUICKSTART.md](QUICKSTART.md).

Beispielausgabe, gekürzt:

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

Dieser Scan meldete im November 2026 114 Befunde: die 109 oben gezählten plus 5
ohne Schweregrad. Die Zahlen ändern sich, wenn die Datenbanken aktualisiert
werden. Drei der neun Komponenten (`freertos`, `lwip`, `cjson`) haben in dieser
SBOM keine CPE; ihre 32 Befunde stammen daher aus der Stichwortsuche. Für 21
davon hat NVD noch nicht analysiert, welche Produkte und Versionen betroffen
sind; sie sind deshalb als unbestätigt markiert. Eine manuelle Prüfung dieser 21
im November 2026 ergab: 6 trafen zu, 12 betrafen andere Produkte oder andere
Versionen, und 3 ließen sich anhand der Beschreibung nicht entscheiden.

## Verwendung

### `scan`: eine SBOM auf Schwachstellen und Lizenzprobleme prüfen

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

`--severity` akzeptiert `critical`, `high`, `medium` (Standard), `low` und
`none`.

### `validate`: Format und Vollständigkeit einer SBOM prüfen

```bash
bomscan validate vendor-sbom.cdx.json
```

### `db`: die lokale Schwachstellendatenbank verwalten

```bash
# Download or update the local database
bomscan db update

# Show database status
bomscan db info

# Copy the database to a file for an air-gapped host, and load it there
bomscan db export vuln-snapshot.db
bomscan db import vuln-snapshot.db
```

### `init`: eine CI-Konfiguration erzeugen

```bash
bomscan init --ci github
```

`init` schreibt `.github/workflows/bomscan.yml` (`--ci github`, der Standard)
oder `gitlab-bomscan.yml` (`--ci gitlab`) und immer `bomscan.toml`. `--ci none`
schreibt nur `bomscan.toml`. Vorhandene Dateien bleiben erhalten, außer mit
`--force`. Die aktuelle CLI liest `bomscan.toml` nicht.

### Exit-Codes

| Code | Bedeutung                                                                                                                                            |
| ---- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0    | Keine Probleme oberhalb des Schweregrad-Schwellenwerts                                                                                               |
| 1    | Schwachstellen oder Lizenzkonflikte gefunden                                                                                                         |
| 2    | Eingabefehler (fehlerhafte SBOM, fehlende Datei) oder unvollständiger Scan (mindestens eine Schwachstellenabfrage fehlgeschlagen); hat Vorrang vor 1 |

`--check-update` und `--self-update` haben eigene Exit-Codes; siehe
„Selbstaktualisierung“.

### Ausgabeformate

- **Tabelle** (Standard): eine lesbare Zusammenfassung im Terminal mit Anzahl je
  Schweregrad und betroffenen Komponenten.
- **JSON** (`--format json`): ein strukturierter Bericht für nachgelagerte
  Werkzeuge und Dashboards.
- **SARIF** (`--format sarif`): SARIF 2.1.0 für GitHub Code Scanning, VS Code
  und andere SARIF-Werkzeuge.
- **HTML** (`--format html`): ein eigenständiger Bericht zum Weitergeben.
- **CRA** (`--format cra`): ein HTML-Bericht, abgebildet auf Anhang I des EU CRA
  (siehe unten).

### Wo jede Komponente nachgeschlagen wird

- **PURL, für die [OSV.dev](https://osv.dev/) Daten hat**: OSV.dev. Das umfasst
  Sprach-Ökosysteme (`pkg:cargo`, `pkg:npm`, `pkg:pypi`, `pkg:maven`,
  `pkg:golang`, `pkg:nuget`, `pkg:gem`, `pkg:composer`, `pkg:hex`, `pkg:pub`,
  `pkg:cran`, `pkg:swift`, `pkg:hackage`, `pkg:bitnami`) und die Distributionen
  `pkg:deb/debian`, `pkg:deb/ubuntu`, `pkg:rpm/redhat`, `pkg:rpm/rocky-linux`
  und `pkg:rpm/suse`. OSV.dev indiziert Debian und Ubuntu nach *Quellpaket*
  (`openssl`, `zlib`), nicht nach Binärpaket (`libssl3`, `zlib1g`). Hat eine
  `pkg:deb`-PURL einen Qualifier `upstream` (wie ihn Syft ausgibt), wird OSV.dev
  nach diesem Quellpaket gefragt. Ohne ihn ist das Quellpaket unbekannt; die
  Komponente wird dann zusätzlich in NVD nachgeschlagen, und Befunde für
  Binärpakete können trotzdem fehlen. Hat eine solche Komponente keine Befunde,
  wird sie als ungeprüft gemeldet, und der CRA-Bericht vergibt für den
  Schwachstellenpunkt kein `PASS` (der Exit-Code ist nicht betroffen). Der
  Qualifier `distro` wird nicht an OSV.dev gesendet; die Ergebnisse umfassen
  daher jedes Release der Distribution, und manche können im ausgelieferten
  Release bereits behoben sein.
- **Alles andere**: [NVD](https://nvd.nist.gov/), über CPE, wenn die SBOM eine
  hat, sonst über Stichwort. Dazu gehören `pkg:deb`-PURLs ohne Qualifier
  `upstream` (zusätzlich zu OSV.dev), Komponenten ohne PURL, `pkg:generic` (in
  Embedded-SBOMs häufig), `pkg:github`, `pkg:conan`, `pkg:apk` und andere
  Distributionen wie OpenWrt, Raspbian, CentOS oder Fedora. Stichworttreffer
  sind ungenau: sie können Fehlalarme enthalten und Schwachstellen übersehen.
  Ein Stichworttreffer gilt als unbestätigt, wenn NVD für die CVE keine Produkt-
  oder Versionsdaten hat oder sie nur für ein ähnlich benanntes Produkt führt
  (zum Beispiel `openssl.js` oder `openssl-feedstock`). Unbestätigte Befunde
  zählen trotzdem für den Exit-Code. CPEs in der SBOM verbessern die Ergebnisse.
- `--nvd` fragt NVD zusätzlich zu OSV.dev für jede Komponente ab.

NVD begrenzt die Abfragerate: ohne API-Schlüssel etwa 6,5 Sekunden pro
Komponente. Mit `BOMSCAN_NVD_API_KEY`
([Schlüssel anfordern](https://nvd.nist.gov/developers/request-an-api-key))
werden NVD-Abfragen etwa zehnmal schneller.

### Online- und Offline-Scans

**Bei Online-Scans wird eine fehlgeschlagene Abfrage nie als „keine
Schwachstellen“ gemeldet.** Schlägt eine Abfrage fehl (Netzwerkfehler,
Ratenbegrenzung, API-Fehler, Ergebnismenge zu groß zum vollständigen Lesen) oder
lässt sich eine Komponente nicht abfragen, wird der Scan in jedem Ausgabeformat
als `SCAN INCOMPLETE` markiert. Die betroffenen Komponenten werden aufgelistet
(die ersten 50 in Berichten, die ersten 10 auf stderr, mit der Anzahl der
übrigen), der Exit-Code ist 2, und der CRA-Bericht vergibt für den
Schwachstellenpunkt kein `PASS`. In SARIF erscheint das als
`invocations[].executionSuccessful: false` mit einer Meldung für jede
aufgelistete fehlgeschlagene Abfrage.

Das gilt nicht für `--offline`. Ein Offline-Scan kennt nur den Inhalt des
lokalen Datenbank-Snapshots, fragt den CISA-KEV-Katalog nicht ab und markiert
keine Komponenten, für die der Snapshot keine Daten hat. Offline erzeugte HTML-
und CRA-Berichte sowie das Badge weisen darauf hin, statt ein sauberes Ergebnis
zu zeigen. Ein sauberes Offline-Ergebnis bedeutet „nichts im Snapshot gefunden“,
nicht „vollständiger Scan“.

`bomscan db update` füllt `~/.bomscan/vuln.db` aus OSV.dev mit einer festen
Liste von Startpaketen. Es ist keine vollständige Kopie von OSV.dev oder NVD.
Kann ein Paket nicht vollständig abgerufen werden, nennt die Aktualisierung es,
endet mit Exit-Code 2 und behält das Datum der letzten vollständigen
Aktualisierung. Ein Offline-Scan lehnt eine Datenbank ab, die 30 Tage oder älter
ist, außer mit `--allow-stale`.

```bash
bomscan db update
bomscan scan --offline product.spdx.json
```

### Bericht zum EU Cyber Resilience Act

Der
[EU Cyber Resilience Act (Regulation 2024/2847)](https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng)
ist am 10. Dezember 2024 in Kraft getreten. Die Pflicht nach Artikel 14, aktiv
ausgenutzte Schwachstellen und schwerwiegende Vorfälle zu melden, gilt ab dem
**11. September 2026**. Die wesentlichen Herstellerpflichten gelten ab dem **11.
Dezember 2027**.

Die Verordnung verlangt von Herstellern, Schwachstellen und Komponenten von
Produkten mit digitalen Elementen zu ermitteln und zu dokumentieren, unter
anderem durch eine SBOM (Anhang I, Teil II). bomscan unterstützt einen Teil
dieser Arbeit: die SBOM-basierte Ermittlung von Schwachstellen und die
Dokumentation der Komponenten. Vollständige CRA-Konformität umfasst mehr
Pflichten, als ein einzelnes Werkzeug abdecken kann.

`--format cra` erzeugt einen HTML-Bericht, der die SBOM-Analyse auf Verweise in
Anhang I des CRA abbildet, mit einer Checkliste und den Belegen für jeden
Status:

```bash
bomscan scan sbom.spdx.json --format cra \
  --product-name "Smart Gateway" \
  --product-version "2.4.1" \
  --manufacturer "Acme Industrial GmbH" \
  --support-period "5 years from 2026-01-01" \
  --update-mechanism "Signed OTA updates over HTTPS" \
  > cra-report.html
```

Die CRA-Optionen sind optional. Fehlt `--product-name`, `--product-version` oder
`--manufacturer`, warnt die CLI, und der Bericht trägt das Banner **DRAFT — NOT
FOR COMPLIANCE USE**. Ein Bericht ohne Produktidentifikation kann nicht als
technische Dokumentation nach Anhang VII dienen.

**Dieser Bericht ist eine Eingabe für die Compliance-Arbeit, keine
Konformitätsbewertung.** Die Konformitätsbewertung ist ein rechtliches Verfahren
nach Artikel 32 und Anhang VIII, durchgeführt vom Hersteller oder einer
notifizierten Stelle, nicht von einem Werkzeug. Der Bericht sagt das selbst.

| Status   | Bedeutung                                                                              |
| -------- | -------------------------------------------------------------------------------------- |
| `PASS`   | Aus der SBOM bestimmbar und erfüllt                                                    |
| `FAIL`   | Aus der SBOM bestimmbar und nicht erfüllt                                              |
| `REVIEW` | Es gibt Befunde, die dieses Werkzeug nicht bewerten kann; Entscheidung beim Hersteller |
| `N/A`    | Aus einer SBOM nicht bestimmbar; erfordert eine Herstellererklärung                    |

- **Schweregrad ist nicht Ausnutzbarkeit.** Anhang I, Teil I, Nummer 2 Buchstabe
  a betrifft *bekannte ausnutzbare* Schwachstellen. Bei einem Online-Scan wird
  `PASS` nur vergeben, wenn keine bekannten Schwachstellen gefunden wurden und
  jede Abfrage erfolgreich war. Ein Eintrag im
  [CISA-KEV-Katalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
  ist ein `FAIL`; andere Befunde und jeder unvollständige Scan sind `REVIEW`.
  Mit `--offline` ist dieser Punkt immer `REVIEW`.
- **Ein Scan ist kein Prozess.** „Verfahren zur Behandlung von Schwachstellen
  vorhanden“ ist immer `N/A`. Anhang I, Teil II verlangt unverzügliche Behebung
  und regelmäßige Tests, was kein einzelner Scan belegt.

### Den eigenen Scanner prüfen

Ein Scan mit „0 Schwachstellen“ konnte möglicherweise gar nichts nachschlagen.
Die SBOMs in
[`crates/bomscan-cli/tests/fixtures/known-answer/`](crates/bomscan-cli/tests/fixtures/known-answer/)
enthalten Komponenten mit bekannten Schwachstellen, zum Beispiel
`pkg:generic/openssl@3.0.8`, betroffen von CVE-2023-2650. Diese Dateien durch
jeden eingesetzten Scanner laufen lassen. Erscheint eine bekannte CVE nicht und
gibt es keine Warnung, kann der Scanner diese Art von Komponente nicht sehen.

### Einschränkungen

- Keine Erzeugung von SBOMs aus Binärdateien oder Firmware.
- Versionen werden als SemVer verglichen; Buchstaben-Suffixe im Stil von OpenSSL
  (`1.0.1g`) werden berücksichtigt. Vierteilige (`1.2.3.4`) und datumsbasierte
  Versionen werden nicht korrekt verglichen.
- Die Regeln für Lizenzkonflikte sind fest eingebaut; eigene Richtlinien werden
  nicht unterstützt.
- CRA-Metadaten werden bei jedem Aufruf übergeben; ein gespeichertes
  Produktprofil gibt es nicht.
- `scan --db <path>` wird akzeptiert, aber noch nicht verwendet: Scans nutzen
  immer `~/.bomscan/vuln.db`.
- Ein Offline-Scan ohne lokale Datenbank bricht mit einem Fehler und Exit-Code 1
  ab, demselben Code wie bei Befunden. `bomscan db info` zeigt, ob die Datenbank
  vorhanden ist.

## Unterstützte GUI-Sprachen

bomscan hat keine grafische Benutzeroberfläche: es ist ein
Kommandozeilenwerkzeug und eine HTTP-API, beide auf Englisch, und die HTML- und
CRA-Berichte werden auf Englisch erzeugt. Dieser Abschnitt ist absichtlich leer.

## Konfiguration

| Einstellung              | Typ               | Standard                    | Zweck                                                     |
| ------------------------ | ----------------- | --------------------------- | --------------------------------------------------------- |
| `BOMSCAN_NVD_API_KEY`    | Umgebungsvariable | nicht gesetzt               | NVD-API-Schlüssel; erhöht die NVD-Ratenbegrenzung         |
| `BOMSCAN_API_KEY`        | Umgebungsvariable | nicht gesetzt               | API-Schlüssel für `scan --sync` (oder `--api-key`)        |
| `BOMSCAN_SERVER_URL`     | Umgebungsvariable | `https://api.shieldbom.com` | Server für `scan --sync` (oder `--server`)                |
| `~/.bomscan/vuln.db`     | Datei             | erzeugt von `db update`     | Lokale Schwachstellendatenbank für `--offline`            |
| `BOMSCAN_NO_SELF_UPDATE` | Umgebungsvariable | nicht gesetzt               | `1` schaltet `--self-update` ab (oder `--no-self-update`) |

Alle Einstellungen und Optionen stehen in [REFERENCE.md](REFERENCE.md) und im
[Administratorhandbuch](documentation/Administrator_Guide.md).

## Sicherheit

- Ein Online-Scan sendet Komponentenkennungen (PURL, CPE oder Name und Version)
  an `api.osv.dev` und `services.nvd.nist.gov` und lädt den CISA-KEV-Katalog von
  `www.cisa.gov`. `--offline` verwenden, wenn der SBOM-Inhalt den Rechner nicht
  verlassen darf.
- `scan --sync` lädt die Scan-Ergebnisse auf den Server in `--server` hoch
  (standardmäßig `https://api.shieldbom.com`). Ohne `--sync` wird nichts
  hochgeladen.
- `init`, `--badge`, `db export` und `db import` schreiben nur innerhalb des
  Zielverzeichnisses: ein Pfad mit `..` oder ein symbolischer Link, der aus ihm
  herausführt, wird abgewiesen, nicht verfolgt. `db import` ersetzt
  `~/.bomscan/vuln.db` atomar.
- `--check-update` und `--self-update` verbinden sich per HTTPS mit
  `gitlab.com`, und nur, wenn eine der beiden Optionen angegeben ist; `bomscan`
  sucht nie von sich aus nach Updates. Eine Selbstaktualisierung wird gegen die
  SHA-256-Liste desselben Releases geprüft, die keine Signatur ist. Siehe
  „Selbstaktualisierung“.
- Die Binärprogramme verwenden den Allokator mimalloc im sicheren Modus. CI und
  der Release-Workflow prüfen die Linux-Binärprogramme mit
  [`scripts/verify_elf_hardening.sh`](scripts/verify_elf_hardening.sh) auf PIE,
  Full RELRO und NX.
- Sicherheitshinweise im Format CSAF 2.1 liegen in [`csaf/`](csaf/).
- Zum Melden einer Schwachstelle siehe [SECURITY.md](SECURITY.md).

## Kompatibilität

Das GitLab-Release enthält vorgefertigte Binärprogramme für diese Ziele:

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

CI führt die Testsuite nur auf `ubuntu-latest` aus. Andere Ziele lassen sich
überall aus dem Quellcode bauen, wo Rust und ein C-Compiler verfügbar sind, sind
aber nicht getestet.

## Dokumentation

- [QUICKSTART.md](QUICKSTART.md): der erste Scan, Schritt für Schritt.
- [Benutzerhandbuch](documentation/User_Guide.md): Scans, Berichte und Einsatz
  in CI.
- [Administratorhandbuch](documentation/Administrator_Guide.md): Installation,
  Datenbank, Server und Betrieb.
- [Fehlerbehebung](documentation/Troubleshooting_Guide.md): häufige Fehler und
  ihre Ursachen.
- [Entwicklerhandbuch](documentation/Developer_Guide.md): Architektur, Tests und
  Werkzeuge.
- [Architektur (arc42)](documentation/arc42/en/): die Architekturdokumentation.
- [Code-Wiki](documentation/wiki/en/overview.md): wo jeder Teil des Codes liegt
  und wie die Teile zusammenspielen; die
  [Code-Landkarte](documentation/wiki/en/codemap.md) geht Verzeichnis für
  Verzeichnis vor.
- [REFERENCE.md](REFERENCE.md): Befehle, Optionen, API-Endpunkte und Exit-Codes.
- [structure.md](structure.md): der Aufbau des Repositorys.
- [CHANGELOG.md](CHANGELOG.md): Änderungen je Release.

## Entwicklung

```bash
cargo build --workspace
cargo test --workspace --all-targets
cargo fmt --check
cargo clippy -- -D warnings
```

Das sind die Befehle, die CI ausführt.

Der Workspace hat drei Crates: `crates/bomscan-core` (Parser, Abgleich,
Berichte), `crates/bomscan-cli` (das Binärprogramm `bomscan`) und
`crates/bomscan-server` (eine HTTP-API). Neben den Unit- und Integrationstests
hat das Repository Property-Tests, Fuzz-Ziele, Kani-Beweise, Miri-Läufe,
Mutationstests, Benchmarks, eine Bruno-API-Suite (`test/bruno`) und eine
Playwright-Berichtssuite (`test/playwright`). Die Fuzzer, Kani, Miri und die
Mutationstests laufen jede Nacht in `.github/workflows/deep-testing.yml`; der
Mutation-Score von `bomscan-core` muss mindestens 90 % betragen. Das
[Entwicklerhandbuch](documentation/Developer_Guide.md) beschreibt, wie sie
ausgeführt werden.

## Mitwirken

Beiträge sind willkommen. Vor einem Pull Request
[CONTRIBUTING.md](CONTRIBUTING.md) lesen. [AUTHORS.md](AUTHORS.md) nennt die
Autoren und [MAINTAINERS.md](MAINTAINERS.md) die aktuellen Maintainer. Bei
Zweifeln, ob eine Änderung zum Projekt passt, zuerst ein Issue eröffnen.

### Roadmap

Die Arbeit gilt derzeit der Genauigkeit der Abfragen: weniger Fehlalarme und
Auslassungen, und sichtbar machen, wenn eine Abfrage nicht möglich war. Ideen,
die **nicht eingeplant** sind und nur auf Nachfrage aufgegriffen werden:
Integration in Yocto und Buildroot, SBOM-Erzeugung aus Binärdateien,
CI/CD-Integrationen und ein Web-Dashboard. Ist eine davon wichtig, bitte ein
Issue eröffnen.

## Lizenz

Lizenziert unter der Apache License, Version 2.0 (`Apache-2.0`). Siehe
[LICENSE](LICENSE).

Sofern nicht ausdrücklich anders angegeben, wird jeder Beitrag, der absichtlich
zur Aufnahme in dieses Projekt eingereicht wird, wie in der Lizenz Apache-2.0
definiert, unter denselben Bedingungen lizenziert, ohne zusätzliche Bedingungen.
