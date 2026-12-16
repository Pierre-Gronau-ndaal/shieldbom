# Security Assessment

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.

## Report Files

| File                                         | Description                                                           |
| -------------------------------------------- | --------------------------------------------------------------------- |
| [0-assessment.md](0-assessment.md)           | This document — executive summary, risk rating, action plan, metadata |
| [0.1-architecture.md](0.1-architecture.md)   | Architecture overview, components, scenarios, tech stack              |
| [1-threatmodel.md](1-threatmodel.md)         | Threat model DFD diagram with element, flow, and boundary tables      |
| [1.1-threatmodel.mmd](1.1-threatmodel.mmd)   | Pure Mermaid DFD source file                                          |
| [2-stride-analysis.md](2-stride-analysis.md) | Full STRIDE-A analysis for all components                             |
| [3-findings.md](3-findings.md)               | Prioritized security findings with remediation                        |

## Executive Summary

ShieldBOM 0.3.5 consists of a command-line SBOM scanner and an optional HTTP
server that stores scan results per account. The CLI is a short-lived local
process without a network listener. Its main protections against hostile SBOM
input are in place and tested: size and component limits, rejection of XML
DOCTYPE and ENTITY declarations, terminal and HTML output encoding, and a strict
outbound TLS policy with bundled Mozilla roots. Its residual risks come from
trust in inputs it cannot verify: the SBOM itself, imported offline databases
and the answers of OSV.dev, NVD and CISA.

The server carries most of the risk. It listens on plain HTTP on a hard-coded
`0.0.0.0:3000`, lets anyone register without verification or rate limit, keeps
no request log, has no way to revoke API keys, sets no per-account storage quota
and runs every database call under one global lock with an unindexed key lookup.
None of these allows one account to read another account's data: account scoping
and parameterized SQL are implemented correctly. The release workflow publishes
binaries without checksums or signatures and runs third-party actions by mutable
tags with a write token.

The analysis covers 12 system elements across 3 trust boundaries.

### Risk Rating: Elevated

The rating is Elevated, not Critical: no finding allows remote code execution or
cross-account data access. It is above Moderate because the server, if exposed
as the code allows, offers six Tier 1 findings to unauthenticated clients, and
because plain HTTP exposes API keys and complete component inventories to anyone
on the network path. Deployments that use only the CLI are at Moderate risk.

> **Note on threat counts:** This analysis identified 46 threats across 10
> components. This count reflects comprehensive STRIDE-A coverage, not systemic
> insecurity. Of these, **7 are directly exploitable** without prerequisites
> (Tier 1). The remaining 39 represent conditional risks and defense-in-depth
> considerations.

## Action Summary

| Tier                                                                                | Description                   | Threats | Findings | Priority         |
| ----------------------------------------------------------------------------------- | ----------------------------- | ------- | -------- | ---------------- |
| [Tier 1](3-findings.md#tier-1--direct-exposure-no-prerequisites)                    | Directly exploitable          | 7       | 6        | 🔴 Critical Risk |
| [Tier 2](3-findings.md#tier-2--conditional-risk-authenticated--single-prerequisite) | Requires authenticated access | 7       | 5        | 🟠 Elevated Risk |
| [Tier 3](3-findings.md#tier-3--defense-in-depth-prior-compromise--host-access)      | Requires prior compromise     | 32      | 15       | 🟡 Moderate Risk |
| **Total**                                                                           |                               | **46**  | **26**   |                  |

### Priority by Tier and CVSS Score (Top 10)

| Finding                                                                                       | Tier | CVSS Score | SDL Severity | Title                                                        |
| --------------------------------------------------------------------------------------------- | ---- | ---------- | ------------ | ------------------------------------------------------------ |
| [FIND-01](3-findings.md#find-01-open-registration-without-email-verification-or-rate-limit)   | T1   | 6.9        | Moderate     | Open registration without email verification or rate limit   |
| [FIND-02](3-findings.md#find-02-unindexed-api-key-lookup-under-one-global-database-lock)      | T1   | 6.9        | Moderate     | Unindexed API key lookup under one global database lock      |
| [FIND-03](3-findings.md#find-03-no-request-or-audit-logging-in-the-server)                    | T1   | 6.9        | Moderate     | No request or audit logging in the server                    |
| [FIND-04](3-findings.md#find-04-registration-response-reveals-registered-email-addresses)     | T1   | 6.9        | Low          | Registration response reveals registered email addresses     |
| [FIND-05](3-findings.md#find-05-internal-error-responses-expose-database-error-text)          | T1   | 6.9        | Low          | Internal error responses expose database error text          |
| [FIND-06](3-findings.md#find-06-existing-control-parameterized-sql-and-request-size-limits)   | T1   | 6.9        | Low          | Existing control: parameterized SQL and request size limits  |
| [FIND-07](3-findings.md#find-07-plain-http-listener-exposes-api-keys-and-reports-in-transit)  | T2   | 8.3        | Important    | Plain HTTP listener exposes API keys and reports in transit  |
| [FIND-08](3-findings.md#find-08-no-per-account-limit-on-stored-scans)                         | T2   | 7.1        | Moderate     | No per-account limit on stored scans                         |
| [FIND-09](3-findings.md#find-09-api-keys-cannot-be-revoked-or-rotated)                        | T2   | 6.0        | Moderate     | API keys cannot be revoked or rotated                        |
| [FIND-10](3-findings.md#find-10-server-stores-client-supplied-scan-counters-without-checking) | T2   | 5.3        | Low          | Server stores client-supplied scan counters without checking |

### Quick Wins

| Finding                                                                                   | Title                                                    | Why Quick                                                                |
| ----------------------------------------------------------------------------------------- | -------------------------------------------------------- | ------------------------------------------------------------------------ |
| [FIND-02](3-findings.md#find-02-unindexed-api-key-lookup-under-one-global-database-lock)  | Unindexed API key lookup under one global database lock  | One `CREATE UNIQUE INDEX` statement in `db::init` removes the table scan |
| [FIND-03](3-findings.md#find-03-no-request-or-audit-logging-in-the-server)                | No request or audit logging in the server                | One tracing layer on the router plus a few log calls                     |
| [FIND-04](3-findings.md#find-04-registration-response-reveals-registered-email-addresses) | Registration response reveals registered email addresses | A change to one error branch in `routes/auth.rs`                         |
| [FIND-05](3-findings.md#find-05-internal-error-responses-expose-database-error-text)      | Internal error responses expose database error text      | A change to one match arm in `errors.rs`                                 |

## Analysis Context & Assumptions

### Analysis Scope

| Constraint  | Description                                                                                                                                                                                           |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Scope       | Workspace crates `shieldbom-core`, `shieldbom-cli` and `shieldbom-server`, and the release workflow `.github/workflows/release.yml`, at commit `d22ef42`                                              |
| Excluded    | Test suites, fuzz and benchmark harnesses, the `ci.yml` and `deep-testing.yml` workflows, CSAF advisories, third-party crate internals, and any deployment infrastructure (none is in the repository) |
| Focus Areas | Server authentication and data isolation, transport security, input handling of SBOM files, integrity of vulnerability data, release supply chain                                                     |

### Infrastructure Context

| Category         | Discovered from Codebase                                                                                                             | Findings Affected                  |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------- |
| Server listener  | Plain TCP on `0.0.0.0:3000`, no TLS, no configuration ([main.rs](../../../crates/shieldbom-server/src/main.rs))                      | FIND-01 to FIND-11                 |
| Server storage   | SQLite `shieldbom-server.db` in the working directory, one `Mutex<Connection>` ([db.rs](../../../crates/shieldbom-server/src/db.rs)) | FIND-02, FIND-08, FIND-14, FIND-26 |
| Outbound TLS     | rustls with *ring*, bundled Mozilla roots ([http.rs](../../../crates/shieldbom-core/src/http.rs))                                    | FIND-22                            |
| Upload target    | `--server` default `https://api.shieldbom.com` ([cli.rs](../../../crates/shieldbom-cli/src/cli.rs))                                  | FIND-15, FIND-16                   |
| Offline database | `$HOME/.shieldbom/vuln.db`, import and export by file copy ([db/mod.rs](../../../crates/shieldbom-core/src/db/mod.rs))               | FIND-17, FIND-19, FIND-24          |
| Release pipeline | Tag-triggered GitHub Actions workflow ([release.yml](../../../.github/workflows/release.yml))                                        | FIND-12, FIND-13                   |

### Needs Verification

| Item                 | Question                                                                                                           | What to Check                                           | Why Uncertain                                                                                             |
| -------------------- | ------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| Server deployment    | Is `shieldbom-server` deployed behind a TLS reverse proxy with port 3000 closed to the network?                    | Production host firewall and proxy configuration        | The repository contains no deployment configuration; FIND-07 and the Tier 1 rating assume direct exposure |
| Default upload host  | Who operates `https://api.shieldbom.com` and does it run this code?                                                | Ownership of the domain and service                     | The default comes from the upstream project; this fork may not operate it (FIND-15)                       |
| Database file mode   | Which file mode does `shieldbom-server.db` get on the target host?                                                 | `ls -l` on the deployed file and the service umask      | The code sets no mode; the result depends on SQLite and the process umask (FIND-14)                       |
| Lookup cost at scale | How much does the unindexed key lookup slow the server with many accounts?                                         | Load test with a large `api_keys` table                 | Not measured in this analysis; FIND-02 is rated with low availability impact for that reason              |
| Redirect handling    | Does the upload client forward the `Authorization` header when the server answers with a redirect to another host? | reqwest redirect policy for the version in `Cargo.lock` | Not verified against the dependency source                                                                |

### Finding Overrides

| Finding ID | Original Severity | Override | Justification                                           | New Status |
| ---------- | ----------------- | -------- | ------------------------------------------------------- | ---------- |
| —          | —                 | —        | No overrides applied. Update this section after review. | —          |

### Additional Notes

The Microsoft Threat Modeling Tool model of the same system is
[shieldbom.tm7](../shieldbom.tm7), and the prose STRIDE summary is
[stride.md](../stride.md). Machine-readable data for later incremental runs is
in `threat-inventory.json` in this folder. Horizontal rules between sections are
left out because the repository's Markdown formatter and linter enforce
conflicting rule styles.

## References Consulted

### Security Standards

| Standard                       | URL                                                                                     | How Used                          |
| ------------------------------ | --------------------------------------------------------------------------------------- | --------------------------------- |
| Microsoft SDL Bug Bar          | <https://www.microsoft.com/en-us/msrc/sdlbugbar>                                        | Severity classification           |
| OWASP Top 10:2025              | <https://owasp.org/Top10/2025/>                                                         | Threat categorization             |
| CVSS 4.0                       | <https://www.first.org/cvss/v4.0/specification-document>                                | Risk scoring                      |
| CWE                            | <https://cwe.mitre.org/>                                                                | Weakness classification           |
| STRIDE                         | <https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-threats> | Threat enumeration                |
| Microsoft Threat Modeling Tool | <https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool>         | Element taxonomy and `.tm7` model |
| Traffic Light Protocol 2.0     | <https://www.first.org/tlp/>                                                            | Sharing label of this report      |

### Component Documentation

| Component                         | Documentation URL                                                                          | Relevant Section                                   |
| --------------------------------- | ------------------------------------------------------------------------------------------ | -------------------------------------------------- |
| axum 0.8                          | <https://docs.rs/axum/0.8/axum/extract/struct.DefaultBodyLimit.html>                       | Default request body limit                         |
| rusqlite                          | <https://docs.rs/rusqlite/>                                                                | Parameter binding                                  |
| rustls                            | <https://docs.rs/rustls/>                                                                  | Crypto providers and certificate verification      |
| reqwest                           | <https://docs.rs/reqwest/>                                                                 | Client builder, TLS and timeouts                   |
| Tera                              | <https://keats.github.io/tera/>                                                            | Autoescaping                                       |
| OSV API                           | <https://google.github.io/osv.dev/api/>                                                    | Query endpoint                                     |
| NVD CVE API 2.0                   | <https://nvd.nist.gov/developers/vulnerabilities>                                          | Request parameters and API key                     |
| CISA KEV catalog                  | <https://www.cisa.gov/known-exploited-vulnerabilities-catalog>                             | Catalogue feed                                     |
| GitHub Actions security hardening | <https://docs.github.com/en/actions/security-guides/security-hardening-for-github-actions> | Pinning actions to a commit SHA, token permissions |

## Report Metadata

| Field              | Value                                                                                                                                           |
| ------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Source Location    | `/Users/cloud/repos/shieldbom/.claude/worktrees/cranky-payne-067707`                                                                            |
| Git Repository     | `https://github.com/Pierre-Gronau-ndaal/shieldbom`                                                                                              |
| Git Branch         | `claude/remove-spdx-headers`                                                                                                                    |
| Git Commit         | `d22ef42` (`2026-12-16 03:14:33 +0100`)                                                                                                         |
| Model              | `Claude Opus 5.5 (claude-opus-5-5)`                                                                                                             |
| Machine Name       | `clouds-MacBook-Pro`                                                                                                                            |
| Analysis Started   | `2026-12-16 02:25:42 UTC`                                                                                                                       |
| Analysis Completed | `2026-12-16 04:50:00 UTC`                                                                                                                       |
| Duration           | `2 h 24 min`                                                                                                                                    |
| Output Folder      | `documentation/threat-model/threat-model-20261216-022542`                                                                                       |
| Prompt             | `Complete the threat model per skills/threat-model-analyst, a valid .tm7 per skills/threat-model-tm7, and documentation/threat-model/stride.md` |

## Classification Reference

| Classification           | Values                                                                                                                                                                      |
| ------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Exploitability Tiers** | **T1** Direct Exposure (no prerequisites) · **T2** Conditional Risk (single prerequisite) · **T3** Defense-in-Depth (multiple prerequisites or infrastructure access)       |
| **STRIDE + Abuse**       | **S** Spoofing · **T** Tampering · **R** Repudiation · **I** Information Disclosure · **D** Denial of Service · **E** Elevation of Privilege · **A** Abuse (feature misuse) |
| **SDL Severity**         | `Critical` · `Important` · `Moderate` · `Low`                                                                                                                               |
| **Remediation Effort**   | `Low` · `Medium` · `High`                                                                                                                                                   |
| **Mitigation Type**      | `Redesign` · `Standard Mitigation` · `Custom Mitigation` · `Existing Control` · `Accept Risk` · `Transfer Risk`                                                             |
| **Threat Status**        | `Open` · `Mitigated` · `Platform`                                                                                                                                           |
| **Incremental Tags**     | `[Existing]` · `[Fixed]` · `[Partial]` · `[New]` · `[Removed]` (incremental reports only)                                                                                   |
| **CVSS**                 | CVSS 4.0 vector with `CVSS:4.0/` prefix                                                                                                                                     |
| **CWE**                  | Hyperlinked CWE ID (e.g., [CWE-306](https://cwe.mitre.org/data/definitions/306.html))                                                                                       |
| **OWASP**                | OWASP Top 10:2025 mapping (e.g., A01:2025 – Broken Access Control)                                                                                                          |

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.
