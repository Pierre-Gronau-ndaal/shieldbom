# bomscan STRIDE Threat Model

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.

This document summarizes the STRIDE threat model of bomscan 0.3.5 at commit
`d22ef42`. The full STRIDE-A report, with every threat, finding, CVSS 4.0 vector
and evidence, is in
[threat-model-20261216-022542](threat-model-20261216-022542/0-assessment.md).
The Microsoft Threat Modeling Tool model of the same system is
[bomscan.tm7](bomscan.tm7).

## Scope

The model covers the `bomscan` command-line tool with the `bomscan-core`
library, the optional `bomscan-server` HTTP API, the local and server SQLite
databases, the OSV.dev, NVD and CISA KEV services, and the release workflow. The
repository contains no deployment configuration, so the model assumes that the
server is reachable over the network as the code allows.

## System and trust boundaries

| Boundary                   | Elements                                                         | Entry points                                                                    |
| -------------------------- | ---------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| Operator host or CI runner | `bomscan` CLI, SBOM file, `$HOME/.bomscan/vuln.db`, report files | Command-line arguments, environment variables, the SBOM file, `db import` files |
| Server host                | `bomscan-server`, `bomscan-server.db`                            | Plain HTTP on `0.0.0.0:3000`                                                    |
| GitHub Actions             | Release workflow                                                 | Push of a `v*` tag                                                              |
| Outside all boundaries     | Operator, HTTP clients, OSV.dev, NVD, CISA KEV                   | Answers of the three vulnerability services                                     |

## Threats by STRIDE category

The analysis found 46 threats: 29 open, 16 mitigated by bomscan's own code and 1
mitigated by the GitHub platform. Seven threats need no prerequisite; all seven
are on the server.

| Category               | Threats | Main open threats                                                                                                                                          |
| ---------------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Spoofing               | 8       | Open registration without verification; API key replay on plain HTTP; no key revocation; upload redirected through `BOMSCAN_SERVER_URL`                    |
| Tampering              | 14      | Unauthenticated SBOM content and imported databases; freshness recorded after failed updates; release archives without integrity data; mutable action tags |
| Repudiation            | 1       | No request or audit log in the server                                                                                                                      |
| Information Disclosure | 10      | Reports and keys in cleartext on plain HTTP; account enumeration; database error text in responses; component inventory sent to OSV.dev and NVD            |
| Denial of Service      | 9       | Unindexed key lookup under one global lock; no per-account storage quota; upload client without timeout                                                    |
| Elevation of Privilege | 2       | Workflow-wide write token in release build jobs                                                                                                            |
| Abuse                  | 2       | Fabricated reports stored as sent; offline PURL matching with unescaped LIKE wildcards                                                                     |

## Controls in place

- Server: parameterized SQL everywhere, every scan query scoped to the account
  of the authenticated key, random UUID v4 scan ids, API keys stored only as
  SHA-256 hashes of 160-bit random secrets, a 2 MiB request body limit and a
  page size clamped to 1 to 100.
- CLI: a 50 MiB file limit checked before reading, a limit of 100,000
  components, rejection of XML DOCTYPE and ENTITY declarations, removal of ANSI
  and control characters from terminal output, Tera autoescaping in HTML
  reports, no overwrite of existing files by `bomscan init` without `--force`
  (one `create_new` call, no check-then-write window), and file writes through a
  `cap_std` directory capability (`bomscan_core::capfs`), so `init`, `--badge`,
  `db export` and `db import` refuse a `..` path or a symlink out of the target
  directory; `db import` replaces `vuln.db` atomically. The SBOM is opened once
  and read up to the 50 MiB limit, so a file swapped or grown after the size
  check is not read without bound.
- Network: rustls with the *ring* provider and only the bundled Mozilla roots,
  connect and request timeouts on the OSV, NVD and KEV clients, capped paging,
  and scan gaps that force exit code 2 when a lookup fails.
- Build: hardened release profile and an ELF hardening check of Linux release
  binaries.

## Priorities

The overall risk rating is Elevated. The findings to address first are:

1. Put the server behind TLS and keep port 3000 off the network (FIND-07).
2. Rate-limit or close public registration and confirm email ownership (FIND-01,
   FIND-04).
3. Index `api_keys.key_hash` and move SQLite calls off the async worker threads
   (FIND-02).
4. Add request and security-event logging (FIND-03).
5. Add key revocation and rotation, and per-account quotas (FIND-08, FIND-09).
6. Pin release actions to commit SHAs, restrict the write token to the release
   job, and publish checksums and signatures (FIND-12, FIND-13).

The finding list with remediation and verification steps is in
[3-findings.md](threat-model-20261216-022542/3-findings.md).

## Maintenance

Update this model after every change to an entry point, a trust boundary, the
server's authentication or storage, or the release workflow. Use the incremental
mode of the threat-model analyst with `threat-model-20261216-022542` as the
baseline, and regenerate `bomscan.tm7` from the new inventory.

## References

- [STRIDE threat categories in the Microsoft Threat Modeling Tool](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-threats)
- [Microsoft Threat Modeling Tool overview](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool)
- [CVSS v4.0 specification (FIRST)](https://www.first.org/cvss/v4.0/specification-document)
- [Common Weakness Enumeration (MITRE)](https://cwe.mitre.org/)
- [OWASP Top 10:2025](https://owasp.org/Top10/2025/)
- [Traffic Light Protocol 2.0 (FIRST)](https://www.first.org/tlp/)
- [Full STRIDE-A assessment](threat-model-20261216-022542/0-assessment.md)
- [Cryptographic inventory](../owasp-asvs/cryptographic-inventory.md)
- [Validation architecture](../owasp-asvs/validation-architecture.md)
- [arc42 section 11: risks and technical debt](../arc42/en/11-risks-and-technical-debt.md)
- [Command and API reference](../../REFERENCE.md)

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.
