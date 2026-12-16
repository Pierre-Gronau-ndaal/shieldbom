# 10. Quality requirements

## Quality tree

| Quality characteristic | Refinement                        | Scenario |
| ---------------------- | --------------------------------- | -------- |
| Correctness            | No false "clean" result           | Q1, Q2   |
| Correctness            | Merged data from several sources  | Q3       |
| Security               | Robust parsing of untrusted SBOMs | Q4, Q5   |
| Security               | Tenant isolation on the server    | Q6       |
| Security               | Hardened binaries                 | Q7       |
| Operability            | Usable in CI pipelines            | Q8       |
| Operability            | Usable without internet access    | Q9       |
| Reliability            | Bounded run time on a bad network | Q10      |
| Maintainability        | Tests detect behavior changes     | Q11      |

## Quality scenarios

| ID  | Stimulus                                                           | Expected response                                                                              | Verified by                                                     |
| --- | ------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------- | --------------------------------------------------------------- |
| Q1  | OSV.dev or NVD returns an error for one component.                 | The component is listed as a scan gap; the CLI prints `SCAN INCOMPLETE` and exits with code 2. | Unit tests in `vuln/`, `models.rs`                              |
| Q2  | The KEV download fails and the scan has findings.                  | A gap for all components is added; exit code 2.                                                | `test_kev_gap_only_when_there_are_findings`                     |
| Q3  | OSV.dev and NVD both report the same CVE for a component.          | One entry with the NVD CVSS score and the OSV.dev fixed version.                               | `test_dedup_*` tests in `vuln/mod.rs`                           |
| Q4  | An attacker supplies a CycloneDX XML file with an external entity. | The parser refuses the file with "XML DOCTYPE/ENTITY declarations are not allowed".            | Tests in `parser/cyclonedx.rs`; fuzz targets                    |
| Q5  | Random bytes are given to any of the four parsers.                 | No panic; parsed names satisfy the sanitization invariant.                                     | `fuzz_drive`, proptest, cargo-fuzz, honggfuzz, AFL++, test-fuzz |
| Q6  | An account requests a scan ID that belongs to another account.     | HTTP 404 `scan <id> not found`.                                                                | Bruno collection in `test/bruno`                                |
| Q7  | A Linux release binary is built.                                   | PIE, Full RELRO and NX are present, or the build fails.                                        | `scripts/verify_elf_hardening.sh` in CI and release             |
| Q8  | A pipeline runs `shieldbom scan` with `--format sarif`.            | SARIF 2.1.0 on standard output; disclaimer on standard error; exit code 0, 1 or 2.             | SARIF tests in `report/sarif.rs`                                |
| Q9  | An air-gapped host gets an exported database.                      | `db import` validates the tables, installs the file, `scan --offline` works.                   | Tests in `db/mod.rs`                                            |
| Q10 | The network silently drops packets to OSV.dev.                     | After 3 unreachable-host failures the remaining components are gaps without further requests.  | `test_unreachable_streak`                                       |
| Q11 | A developer changes a condition in `shieldbom-core`.               | cargo-mutants detects the change; the mutation score floor is 90 %.                            | `mutants` job in `deep-testing.yml`                             |
| Q12 | A client sends `GET /api/v1/scans?limit=-1`.                       | The limit is clamped to 1 to 100, so the page cap holds.                                       | `page_bounds_*` tests in `routes/scans.rs`                      |
| Q13 | An HTML or CRA report shows an SBOM field with `<script>`.         | The text is HTML-escaped by Tera; the Playwright and axe suite checks the rendered reports.    | Tests in `report/html.rs`, `test/playwright`                    |

## References

Method and quality models:

- [arc42 overview](https://arc42.org/overview)
- [arc42 documentation: section 10, quality requirements](https://docs.arc42.org/section-10/)
- [arc42 quality model](https://quality.arc42.org/)
- [ISO/IEC 25010:2023, product quality model](https://www.iso.org/standard/78176.html)

Specifications and guidance:

- [OASIS SARIF 2.1.0 specification](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)
- [OWASP XML External Entity Prevention Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/XML_External_Entity_Prevention_Cheat_Sheet.html)

Test tools:

- [proptest book](https://proptest-rs.github.io/proptest/)
- [Rust Fuzz Book: cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)
- [honggfuzz](https://github.com/google/honggfuzz)
- [AFL++ documentation](https://aflplus.plus/docs/)
- [test-fuzz](https://github.com/trailofbits/test-fuzz)
- [cargo-mutants documentation](https://mutants.rs/)
- [Bruno CLI documentation](https://docs.usebruno.com/bru-cli/overview)
- [Playwright test documentation](https://playwright.dev/docs/intro)
- [axe-core for Playwright](https://playwright.dev/docs/accessibility-testing)
- [Tera template engine](https://keats.github.io/tera/)

Related documents in this repository:

- [Section 1: introduction and goals](01-introduction-and-goals.md)
- [Section 8: cross-cutting concepts](08-cross-cutting-concepts.md)
- [Test sequences](../../Test_Sequences.md)
- [`crates/shieldbom-core/src/vuln/mod.rs`](../../../crates/shieldbom-core/src/vuln/mod.rs)
- [`crates/shieldbom-core/src/parser/cyclonedx.rs`](../../../crates/shieldbom-core/src/parser/cyclonedx.rs)
- [`crates/shieldbom-core/src/report/sarif.rs`](../../../crates/shieldbom-core/src/report/sarif.rs)
- [`crates/shieldbom-core/src/report/html.rs`](../../../crates/shieldbom-core/src/report/html.rs)
- [`crates/shieldbom-core/src/db/mod.rs`](../../../crates/shieldbom-core/src/db/mod.rs)
- [`crates/shieldbom-server/src/routes/scans.rs`](../../../crates/shieldbom-server/src/routes/scans.rs)
- [`scripts/verify_elf_hardening.sh`](../../../scripts/verify_elf_hardening.sh)
- [Deep-testing workflow `deep-testing.yml`](../../../.github/workflows/deep-testing.yml)
- [Bruno API suite README](../../../test/bruno/run.README.md)
- [Playwright report suite README](../../../test/playwright/run.README.md)
