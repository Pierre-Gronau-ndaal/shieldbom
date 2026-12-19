# Glossario

**Ambient authority**: il diritto di un processo di aprire qualunque percorso.
bomscan lo usa solo in `capfs::open_ambient_dir`; vedere
[capfs](entities/capfs.md).

**Analisi offline**: `scan --offline`, solo con il database locale; vedere
[offline-mode](concepts/offline-mode.md).

**CISA KEV**: il catalogo Known Exploited Vulnerabilities della CISA
statunitense. I risultati che vi compaiono ricevono `in_kev` e una scadenza;
vedere [vuln-router](entities/vuln-router.md).

**Componente non verificato**: un pacchetto binario Debian/Ubuntu senza
risultati e senza nome del pacchetto sorgente; vedere
[scan-completeness](concepts/scan-completeness.md).

**CPE**: Common Platform Enumeration, lo schema di denominazione dei prodotti
usato dalla NVD; vedere [nvd-client](entities/nvd-client.md).

**CRA**: il Cyber Resilience Act dell'UE. `--format cra` scrive un rapporto CRA;
vedere [report](entities/report.md).

**CycloneDX**: uno standard per gli SBOM; bomscan legge le versioni da 1.4 a 1.7
in JSON e XML; vedere [parser](entities/parser.md).

**Deep testing**: il workflow notturno `.github/workflows/deep-testing.yml`;
vedere [testing-strategy](concepts/testing-strategy.md).

**fuzz_drive**: i corpi di fuzzing comuni in `parser/mod.rs`; vedere
[parser](entities/parser.md).

**Kani**: un model checker per Rust; dimostrazioni per `version.rs`; vedere
[version](entities/version.md).

**Lacuna dell'analisi**: una ricerca che non ha dato una risposta affidabile
(`ScanGap`); porta il codice di uscita a 2; vedere
[scan-completeness](concepts/scan-completeness.md).

**NVD**: la National Vulnerability Database statunitense; vedere
[nvd-client](entities/nvd-client.md).

**OSV.dev**: il database e l'API Open Source Vulnerabilities; vedere
[osv-client](entities/osv-client.md).

**Pacchetti iniziali**: i 16 pacchetti che `db update` scarica; vedere
[local-database](entities/local-database.md).

**PURL**: Package URL (`pkg:type/namespace/name@version?qualifiers`), usato per
instradare un componente; vedere [vuln-router](entities/vuln-router.md).

**Qualificatore `upstream`**: il qualificatore PURL che indica il pacchetto
sorgente Debian; vedere [osv-client](entities/osv-client.md).

**Risultato non confermato**: un risultato che la NVD non ha potuto confermare
per questa versione (`VulnMatch::unconfirmed`); vedere
[nvd-client](entities/nvd-client.md).

**SARIF**: Static Analysis Results Interchange Format 2.1.0; vedere
[report](entities/report.md).

**SBOM**: Software Bill of Materials.

**SPDX**: uno standard per gli SBOM; bomscan legge SPDX 2.3 JSON e Tag-Value;
vedere [parser](entities/parser.md).

**Versione dello schema**: la versione della struttura del database locale in
`PRAGMA user_version`, ora 2; vedere
[local-database](entities/local-database.md).

**Workflow isolato dalla rete**: spostare il database locale su un host senza
rete con `db export` e `db import`; vedere
[offline-mode](concepts/offline-mode.md).
