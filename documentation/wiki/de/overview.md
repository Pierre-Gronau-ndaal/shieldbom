# Überblick

## Was dieses Projekt tut

bomscan ist ein Kommandozeilen-Scanner für Schwachstellen in SBOMs von Embedded-
und IoT-Software. Er liest eine Datei im Format SPDX 2.3 oder CycloneDX 1.4 bis
1.7, fragt jede Komponente bei OSV.dev und der NVD ab, markiert Befunde, die im
Katalog CISA Known Exploited Vulnerabilities stehen, prüft Lizenzen und schreibt
einen Bericht als Tabelle, JSON, SARIF, HTML oder EU-CRA-Bericht. Der Exit-Code
ist für CI-Pipelines gedacht. bomscan ist ein Fork von ShieldBOM (siehe die
Paketbeschreibungen in `crates/*/Cargo.toml`).

Die Grundregel des Entwurfs: Ein Ergebnis, das nicht vollständig geprüft werden
konnte, wird nie als sauber dargestellt (siehe
[scan-completeness](concepts/scan-completeness.md)).

## Architektur auf einen Blick

Ein Scan, der Reihe nach (`commands::scan` in `crates/bomscan-cli/src/main.rs`):

1. [parser](entities/parser.md) macht aus der Datei eine Liste von
   `Component`-Werten ([data-model](entities/data-model.md)).
2. [vuln-router](entities/vuln-router.md) schickt jede Komponente an den
   [osv-client](entities/osv-client.md), den
   [nvd-client](entities/nvd-client.md) oder an beide, führt die Befunde
   zusammen und ergänzt den KEV-Status. Mit `--offline` antwortet stattdessen
   die [local-database](entities/local-database.md) (siehe
   [offline-mode](concepts/offline-mode.md)).
3. Die Lizenzprüfung läuft über dieselben Komponenten.
4. [report](entities/report.md) gibt den `AnalysisReport` aus; der Exit-Code
   stammt aus `AnalysisReport::exit_code`.

Querschnittliche Teile:

- [http-tls](entities/http-tls.md): Jeder ausgehende Client nutzt rustls mit
  *ring* und den mitgelieferten Mozilla-Wurzelzertifikaten.
- [capfs](entities/capfs.md): Jeder Dateischreibvorgang läuft über eine
  `cap_std`-Verzeichnis-Capability.
- [version](entities/version.md): Versionsparsing und Bereichsprüfungen für den
  Abgleich.
- [self-update](entities/self-update.md): `--check-update` und `--self-update`
  gegen den GitLab-Release-Host.
- [server](entities/server.md): eine optionale API, die hochgeladene
  Scan-Ergebnisse speichert (`scan --sync`).

Die drei Crates: `bomscan-core` (Bibliothek), `bomscan-cli` (Paket `bomscan`,
Binärprogramm und Bibliothek `bomscan_cli`) und `bomscan-server` (nicht
veröffentlicht). Siehe [codemap](codemap.md).

## Wo anfangen

- Zum Benutzen von bomscan: [LIESMICH.md](../../../LIESMICH.md),
  [QUICKSTART.md](../../../QUICKSTART.md) und das
  [Benutzerhandbuch](../../User_Guide.de.md).
- Zum Betrieb in Produktion oder ohne Netzwerkverbindung: das
  [Administratorhandbuch](../../Administrator_Guide.de.md).
- Zum Ändern des Codes: das [Entwicklerhandbuch](../../Developer_Guide.de.md),
  [CONTRIBUTING.md](../../../CONTRIBUTING.md), danach [codemap](codemap.md) und
  [testing-strategy](concepts/testing-strategy.md).
- Für Architekturentscheidungen:
  [arc42](../../arc42/en/01-introduction-and-goals.md) und das
  [Bedrohungsmodell](../../threat-model/stride.md).
- Für Optionen und Formate: [REFERENCE.md](../../../REFERENCE.md); bei
  Problemen: das [Fehlerbehebungshandbuch](../../Troubleshooting_Guide.de.md).
