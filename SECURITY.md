# Security Policy

## Reporting a Vulnerability

If you discover a security vulnerability in bomscan, please report it
responsibly.

**Do NOT open a public issue for security vulnerabilities.**

Instead, please open a
[confidential issue on GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan/-/issues)
in the primary repository. Select "This issue is confidential" before you
submit it. As an alternative, open a
[GitHub Security Advisory](https://github.com/Pierre-Gronau-ndaal/shieldbom/security/advisories/new)
on the GitHub mirror.

Include:

- Description of the vulnerability
- Steps to reproduce
- Potential impact
- Suggested fix (if any)

## Response Timeline

- **Acknowledgment**: Within 48 hours
- **Initial assessment**: Within 1 week
- **Fix or mitigation**: Depends on severity, but we aim for patches within 30
  days for critical issues

## Scope

This policy covers the bomscan CLI tool and its dependencies. Issues in upstream
vulnerability databases (NVD, OSV) should be reported to those projects
directly.

## Supported Versions

| Version           | Supported                                                        |
| ----------------- | ---------------------------------------------------------------- |
| 0.3.1 and later   | Yes                                                              |
| 0.3.0 and earlier | No (can under-report vulnerabilities; upgrade to 0.3.1 or later) |
