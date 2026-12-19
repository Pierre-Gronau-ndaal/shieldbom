# Glosario

**Flujo de trabajo aislado (air-gapped)**: trasladar la base de datos local a un
equipo sin red con `db export` y `db import`; véase
[offline-mode](concepts/offline-mode.md).

**Autoridad ambiental (ambient authority)**: el derecho de un proceso a abrir
cualquier ruta. bomscan la usa solo en `capfs::open_ambient_dir`; véase
[capfs](entities/capfs.md).

**CISA KEV**: el catálogo Known Exploited Vulnerabilities de la CISA
estadounidense. Los hallazgos que figuran en él reciben `in_kev` y una fecha
límite; véase [vuln-router](entities/vuln-router.md).

**CPE**: Common Platform Enumeration, el esquema de nombres de productos que usa
la NVD; véase [nvd-client](entities/nvd-client.md).

**CRA**: la Cyber Resilience Act (Ley de Ciberresiliencia) de la UE.
`--format cra` genera un informe CRA; véase [report](entities/report.md).

**CycloneDX**: un estándar de SBOM; bomscan lee las versiones 1.4 a 1.7 en JSON
y XML; véase [parser](entities/parser.md).

**Pruebas profundas (deep testing)**: el flujo de trabajo nocturno
`.github/workflows/deep-testing.yml`; véase
[testing-strategy](concepts/testing-strategy.md).

**fuzz_drive**: los cuerpos de fuzzing compartidos en `parser/mod.rs`; véase
[parser](entities/parser.md).

**Kani**: un verificador de modelos para Rust; pruebas formales para
`version.rs`; véase [version](entities/version.md).

**NVD**: la National Vulnerability Database de Estados Unidos; véase
[nvd-client](entities/nvd-client.md).

**Análisis sin conexión**: `scan --offline`, solo con la base de datos local;
véase [offline-mode](concepts/offline-mode.md).

**OSV.dev**: la base de datos y la API Open Source Vulnerabilities; véase
[osv-client](entities/osv-client.md).

**PURL**: Package URL (`pkg:type/namespace/name@version?qualifiers`), que se usa
para encaminar un componente; véase [vuln-router](entities/vuln-router.md).

**SARIF**: Static Analysis Results Interchange Format 2.1.0; véase
[report](entities/report.md).

**SBOM**: Software Bill of Materials (lista de materiales de software).

**Laguna de análisis (scan gap)**: una consulta que no dio una respuesta fiable
(`ScanGap`); hace que el código de salida sea 2; véase
[scan-completeness](concepts/scan-completeness.md).

**Versión del esquema**: la versión de la estructura de la base de datos local
en `PRAGMA user_version`, actualmente 2; véase
[local-database](entities/local-database.md).

**Paquetes semilla**: los 16 paquetes que descarga `db update`; véase
[local-database](entities/local-database.md).

**SPDX**: un estándar de SBOM; bomscan lee SPDX 2.3 en JSON y en Tag-Value;
véase [parser](entities/parser.md).

**Hallazgo sin confirmar**: un hallazgo que la NVD no pudo confirmar para esta
versión (`VulnMatch::unconfirmed`); véase [nvd-client](entities/nvd-client.md).

**Componente sin verificar**: un paquete binario de Debian/Ubuntu sin hallazgos
y sin nombre de paquete fuente; véase
[scan-completeness](concepts/scan-completeness.md).

**Calificador `upstream`**: el calificador PURL que indica el paquete fuente de
Debian; véase [osv-client](entities/osv-client.md).
