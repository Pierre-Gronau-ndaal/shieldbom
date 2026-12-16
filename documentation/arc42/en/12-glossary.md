# 12. Glossary

| Term                 | Definition                                                                                                      |
| -------------------- | --------------------------------------------------------------------------------------------------------------- |
| AnalysisReport       | The result type of a scan in `shieldbom-core`: components, findings, license issues, gaps, statistics.          |
| API key              | Server credential of the form `sk_live_` plus 40 hex characters, sent as `Authorization: Bearer`.               |
| CISA KEV             | Known Exploited Vulnerabilities catalogue of the US Cybersecurity and Infrastructure Security Agency.           |
| CPE                  | Common Platform Enumeration, the product naming scheme that NVD uses.                                           |
| CRA                  | EU Cyber Resilience Act. `--format cra` renders an HTML report that supports CRA technical documentation.       |
| CSAF                 | Common Security Advisory Framework. The repository keeps its advisories under `csaf/`.                          |
| CVE                  | Common Vulnerabilities and Exposures identifier.                                                                |
| CVSS                 | Common Vulnerability Scoring System. ShieldBOM computes CVSS v3 base scores from OSV.dev vectors.               |
| CycloneDX            | OWASP SBOM standard. ShieldBOM reads versions 1.4 to 1.7 in JSON and XML.                                       |
| Gap (scan gap)       | A lookup that failed or was not possible. Any gap makes the scan incomplete and the exit code 2.                |
| KEV due date         | Remediation date from the KEV catalogue, attached to a matching finding.                                        |
| NVD                  | National Vulnerability Database of NIST, queried through the CVE API 2.0.                                       |
| Offline mode         | `scan --offline`: matching against the local SQLite database only.                                              |
| OSV.dev              | Open Source Vulnerabilities database and API.                                                                   |
| PURL                 | Package URL, for example `pkg:cargo/serde@1.0.0`. Used to route a component to OSV.dev.                         |
| SARIF                | Static Analysis Results Interchange Format, version 2.1.0, used by code-scanning tools.                         |
| SBOM                 | Software Bill of Materials: the list of components in a software product.                                       |
| SPDX                 | Linux Foundation SBOM standard. ShieldBOM reads SPDX 2.3 in JSON and tag-value.                                 |
| Unverified component | A Debian or Ubuntu binary package without source package information. An empty result for it cannot be trusted. |
| XXE                  | XML External Entity attack. Prevented by rejecting `DOCTYPE` and `ENTITY` declarations.                         |

## References

Method:

- [arc42 overview](https://arc42.org/overview)
- [arc42 documentation: section 12, glossary](https://docs.arc42.org/section-12/)

Specifications and services:

- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695: CPE 2.3 naming specification](https://csrc.nist.gov/pubs/ir/7695/final)
- [Regulation (EU) 2024/2847, the Cyber Resilience Act](https://eur-lex.europa.eu/eli/reg/2024/2847/oj)
- [OASIS CSAF 2.1 specification](https://docs.oasis-open.org/csaf/csaf/v2.1/)
- [CVE program](https://www.cve.org/)
- [FIRST CVSS specification](https://www.first.org/cvss/specification-document)
- [CycloneDX specification overview](https://cyclonedx.org/specification/overview/)
- [NVD Vulnerability API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [OSV schema](https://ossf.github.io/osv-schema/)
- [OSV.dev API documentation](https://google.github.io/osv.dev/api/)
- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)
- [OASIS SARIF 2.1.0 specification](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)
- [SPDX 2.3 specification](https://spdx.github.io/spdx-spec/v2.3/)
- [OWASP XML External Entity Prevention Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/XML_External_Entity_Prevention_Cheat_Sheet.html)

Related documents in this repository:

- [ShieldBOM reference: commands, options and HTTP API](../../../REFERENCE.md)
- [User guide](../../User_Guide.md)
- [CSAF advisories](../../../csaf/2026/)
- [`crates/shieldbom-core/src/models.rs`](../../../crates/shieldbom-core/src/models.rs)
