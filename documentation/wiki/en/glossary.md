# Glossary

**Air-gapped workflow**: moving the local database to a host without network
with `db export` and `db import`; see [offline-mode](concepts/offline-mode.md).

**Ambient authority**: the right of a process to open any path. bomscan uses it
only in `capfs::open_ambient_dir`; see [capfs](entities/capfs.md).

**CISA KEV**: the Known Exploited Vulnerabilities catalogue of the US CISA.
Findings in it get `in_kev` and a due date; see
[vuln-router](entities/vuln-router.md).

**CPE**: Common Platform Enumeration, the product naming scheme NVD uses; see
[nvd-client](entities/nvd-client.md).

**CRA**: the EU Cyber Resilience Act. `--format cra` writes a CRA report; see
[report](entities/report.md).

**CycloneDX**: an SBOM standard; bomscan reads versions 1.4 to 1.7 in JSON and
XML; see [parser](entities/parser.md).

**Deep testing**: the nightly workflow `.github/workflows/deep-testing.yml`; see
[testing-strategy](concepts/testing-strategy.md).

**fuzz_drive**: the shared fuzz bodies in `parser/mod.rs`; see
[parser](entities/parser.md).

**Kani**: a model checker for Rust; proofs for `version.rs`; see
[version](entities/version.md).

**NVD**: the US National Vulnerability Database; see
[nvd-client](entities/nvd-client.md).

**Offline scan**: `scan --offline`, local database only; see
[offline-mode](concepts/offline-mode.md).

**OSV.dev**: the Open Source Vulnerabilities database and API; see
[osv-client](entities/osv-client.md).

**PURL**: Package URL (`pkg:type/namespace/name@version?qualifiers`), used to
route a component; see [vuln-router](entities/vuln-router.md).

**SARIF**: Static Analysis Results Interchange Format 2.1.0; see
[report](entities/report.md).

**SBOM**: Software Bill of Materials.

**Scan gap**: a lookup that did not give a trustworthy answer (`ScanGap`); makes
the exit code 2; see [scan-completeness](concepts/scan-completeness.md).

**Schema version**: the layout version of the local database in
`PRAGMA user_version`, now 2; see [local-database](entities/local-database.md).

**Seed packages**: the 16 packages `db update` fetches; see
[local-database](entities/local-database.md).

**SPDX**: an SBOM standard; bomscan reads SPDX 2.3 JSON and Tag-Value; see
[parser](entities/parser.md).

**Unconfirmed finding**: a finding NVD could not confirm for this version
(`VulnMatch::unconfirmed`); see [nvd-client](entities/nvd-client.md).

**Unverified component**: a Debian/Ubuntu binary package with no findings and no
source package name; see [scan-completeness](concepts/scan-completeness.md).

**`upstream` qualifier**: the PURL qualifier that names the Debian source
package; see [osv-client](entities/osv-client.md).
