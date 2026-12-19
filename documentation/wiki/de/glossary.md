# Glossar

**Air-Gap-Ablauf**: das Übertragen der lokalen Datenbank auf einen Host ohne
Netzwerk mit `db export` und `db import`; siehe
[offline-mode](concepts/offline-mode.md).

**Ambient Authority**: das Recht eines Prozesses, jeden beliebigen Pfad zu
öffnen. bomscan nutzt es nur in `capfs::open_ambient_dir`; siehe
[capfs](entities/capfs.md).

**CISA KEV**: der Katalog Known Exploited Vulnerabilities der US-Behörde CISA.
Befunde darin erhalten `in_kev` und ein Fälligkeitsdatum; siehe
[vuln-router](entities/vuln-router.md).

**CPE**: Common Platform Enumeration, das Benennungsschema für Produkte, das die
NVD nutzt; siehe [nvd-client](entities/nvd-client.md).

**CRA**: der EU Cyber Resilience Act. `--format cra` schreibt einen CRA-Bericht;
siehe [report](entities/report.md).

**CycloneDX**: ein SBOM-Standard; bomscan liest die Versionen 1.4 bis 1.7 in
JSON und XML; siehe [parser](entities/parser.md).

**Deep Testing**: der nächtliche Workflow `.github/workflows/deep-testing.yml`;
siehe [testing-strategy](concepts/testing-strategy.md).

**fuzz_drive**: die gemeinsamen Fuzz-Rümpfe in `parser/mod.rs`; siehe
[parser](entities/parser.md).

**Kani**: ein Model Checker für Rust; Beweise für `version.rs`; siehe
[version](entities/version.md).

**NVD**: die US National Vulnerability Database; siehe
[nvd-client](entities/nvd-client.md).

**Offline-Scan**: `scan --offline`, nur mit der lokalen Datenbank; siehe
[offline-mode](concepts/offline-mode.md).

**OSV.dev**: die Datenbank und API Open Source Vulnerabilities; siehe
[osv-client](entities/osv-client.md).

**PURL**: Package URL (`pkg:type/namespace/name@version?qualifiers`), dient zum
Weiterleiten einer Komponente; siehe [vuln-router](entities/vuln-router.md).

**SARIF**: Static Analysis Results Interchange Format 2.1.0; siehe
[report](entities/report.md).

**SBOM**: Software Bill of Materials (Software-Stückliste).

**Scan-Lücke**: eine Abfrage, die keine vertrauenswürdige Antwort lieferte
(`ScanGap`); führt zu Exit-Code 2; siehe
[scan-completeness](concepts/scan-completeness.md).

**Schemaversion**: die Layoutversion der lokalen Datenbank in
`PRAGMA user_version`, derzeit 2; siehe
[local-database](entities/local-database.md).

**Seed-Pakete**: die 16 Pakete, die `db update` abruft; siehe
[local-database](entities/local-database.md).

**SPDX**: ein SBOM-Standard; bomscan liest SPDX 2.3 als JSON und Tag-Value;
siehe [parser](entities/parser.md).

**Unbestätigter Befund**: ein Befund, den die NVD für diese Version nicht
bestätigen konnte (`VulnMatch::unconfirmed`); siehe
[nvd-client](entities/nvd-client.md).

**Ungeprüfte Komponente**: ein Debian/Ubuntu-Binärpaket ohne Befunde und ohne
Namen des Quellpakets; siehe [scan-completeness](concepts/scan-completeness.md).

**Qualifier `upstream`**: der PURL-Qualifier, der das Debian-Quellpaket nennt;
siehe [osv-client](entities/osv-client.md).
