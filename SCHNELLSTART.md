# bomscan-Schnellstart

Diese Anleitung baut bomscan aus dem Quellcode und führt eine erste Prüfung und
einen ersten Scan der Beispiel-SBOM aus, die im Repository enthalten ist.

## Voraussetzungen

- Git.
- Eine Rust-Toolchain mit Cargo. CI verwendet die aktuelle stabile Toolchain.
  Der Workspace legt keine minimale unterstützte Rust-Version fest.
- Ein C-Compiler. Das mitgelieferte SQLite und der TLS-Provider `ring`
  kompilieren C-Code.
- Netzwerkzugang zu GitLab und crates.io für den Build.
- Netzwerkzugang zu `api.osv.dev`, `services.nvd.nist.gov` und `www.cisa.gov`
  für einen Online-Scan.

Für diese Schritte sind keine Administratorrechte nötig.

## Installation

1. Das Repository klonen und in das Verzeichnis wechseln:

   ```bash
   git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
   cd ndaal_public_bomscan
   ```

2. Das Binärprogramm `bomscan` bauen:

   ```bash
   cargo build --release --locked -p bomscan
   ```

   Der Build legt das Binärprogramm unter `target/release/bomscan` ab.

### Weitere Installationswege

Die ersten Schritte nutzen die Beispiel-SBOM im geklonten Repository. Das
Repository daher auch bei diesen Installationswegen klonen. Danach `bomscan`
statt `./target/release/bomscan` ausführen.

- Installation von crates.io. Cargo baut das Binärprogramm aus dem Quellcode:

  ```bash
  cargo install bomscan --locked
  ```

- Installation des vorgefertigten Binärprogramms aus dem
  [GitLab-Release](https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases)
  mit [cargo-binstall](https://github.com/cargo-bins/cargo-binstall):

  ```bash
  cargo binstall bomscan
  ```

- Das vorgefertigte Binärprogramm aus dem GitLab-Release herunterladen und mit
  `sha256sum -c` (Linux) oder `shasum -a 256 -c` (macOS) gegen
  `bomscan-0.3.6-SHA256SUMS.txt` prüfen. Der Abschnitt Installation im LIESMICH
  zeigt die Befehle.

## Installation prüfen

Die Version anzeigen:

```bash
./target/release/bomscan --version
```

Der Befehl gibt den Namen und die Version aus, zum Beispiel `bomscan 0.3.6`.

## Erste Schritte

1. Die Beispiel-SBOM prüfen. Dieser Schritt nutzt kein Netzwerk:

   ```bash
   ./target/release/bomscan validate examples/smart-gateway-firmware.spdx.json
   ```

   Der Befehl gibt `Valid SPDX 2.3 (JSON) with 9 components` aus.

2. Die Beispiel-SBOM scannen. Dieser Schritt nutzt das Netzwerk:

   ```bash
   ./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json
   ```

   Der Befehl zeigt die Schwachstellen und Lizenzprobleme in einer Tabelle. Das
   Beispiel enthält Komponenten mit bekannten Schwachstellen; der Befehl endet
   daher mit Exit-Code 1. Exit-Code 2 bedeutet, dass eine Abfrage fehlgeschlagen
   und der Scan unvollständig ist.

3. Das Ergebnis als JSON in eine Datei schreiben:

   ```bash
   ./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json --format json > scan.json
   ```

## Konfiguration

Ohne NVD-API-Schlüssel dauern NVD-Abfragen etwa 6,5 Sekunden pro Komponente. Zum
Beschleunigen den Schlüssel vor dem Scan setzen:

```bash
export BOMSCAN_NVD_API_KEY="<your-nvd-api-key>"
```

`<your-nvd-api-key>` durch den von NVD zugesandten Schlüssel ersetzen.

## Nächste Schritte

- [README.md](README.md): Funktionen, Ausgabeformate und Offline-Scans.
- [Benutzerhandbuch](documentation/User_Guide.md): Scans, Berichte und Einsatz
  in CI.
- [Administratorhandbuch](documentation/Administrator_Guide.md): Installation,
  Datenbank und Server.
- [Fehlerbehebung](documentation/Troubleshooting_Guide.md): häufige Fehler.
- [REFERENCE.md](REFERENCE.md): alle Befehle, Optionen und Exit-Codes.

## Deinstallation

Zum Entfernen der Software das geklonte Verzeichnis `ndaal_public_bomscan`
löschen. Nach einer Installation mit `cargo install` oder `cargo binstall`
zusätzlich `cargo uninstall bomscan` ausführen.

`bomscan db update` schreibt die lokale Schwachstellendatenbank nach
`~/.bomscan/vuln.db`. Das Löschen des Klons entfernt diese Datei nicht.

> **HINWEIS:** Der nächste Befehl löscht die lokale Schwachstellendatenbank.
> Offline-Scans sind erst wieder möglich, nachdem `bomscan db update` oder
> `bomscan db import` erneut ausgeführt wurde.

```bash
rm -r ~/.bomscan
```

## Referenzen

- [Install Rust](https://www.rust-lang.org/tools/install): die offizielle
  Installationsanleitung für Rust und Cargo.
- [cargo build](https://doc.rust-lang.org/cargo/commands/cargo-build.html): die
  Cargo-Befehlsreferenz für den Build-Schritt.
- [Git-Dokumentation](https://git-scm.com/doc): die Referenz für `git clone`.
- [SPDX-2.3-Spezifikation](https://spdx.github.io/spdx-spec/v2.3/): das Format
  der Beispiel-SBOM.
- [OSV.dev-API](https://google.github.io/osv.dev/api/): die Schwachstellen-API,
  die der Scan abfragt.
- [NVD CVE API 2.0](https://nvd.nist.gov/developers/vulnerabilities): die
  NVD-API, die der Scan abfragt.
- [NVD-API-Schlüssel anfordern](https://nvd.nist.gov/developers/request-an-api-key):
  hier gibt es einen Schlüssel für `BOMSCAN_NVD_API_KEY`.
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog):
  der Katalog, den der Scan herunterlädt.
- [README.md](README.md), [REFERENCE.md](REFERENCE.md),
  [Benutzerhandbuch](documentation/User_Guide.md),
  [Administratorhandbuch](documentation/Administrator_Guide.md) und
  [Fehlerbehebung](documentation/Troubleshooting_Guide.md): die zugehörigen
  bomscan-Dokumente.
