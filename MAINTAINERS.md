# Maintainers

Report security issues as described in [SECURITY.md](SECURITY.md), not to a
maintainer directly and not in a public issue.

This repository is the fork
[vPierre/ndaal_public_bomscan](https://gitlab.com/vPierre/ndaal_public_bomscan)
of [kazu11max17/shieldbom](https://github.com/kazu11max17/shieldbom). The GitHub
repository
[Pierre-Gronau-ndaal/shieldbom](https://github.com/Pierre-Gronau-ndaal/shieldbom)
is a mirror. This file lists who decides on the fork.

## People

| Name          | GitHub handle          | Role | Contact    |
| ------------- | ---------------------- | ---- | ---------- |
| Pierre Gronau | `@Pierre-Gronau-ndaal` | Lead | via GitHub |

Kazuma Koga (`@kazu11max17`) is the original author and maintains the upstream
repository. He is not a maintainer of this fork; see [AUTHORS.md](AUTHORS.md).

Roles:

- **Lead**: makes the final decision, merges and releases.
- **Maintainer**: merges in their areas.
- **Reviewer**: reviews, does not merge.

## Areas

The repository has no `CODEOWNERS` file, so no paths are assigned to individual
owners. Until areas are defined, the lead owns every path.

| Area            | Paths | Maintainers   | Reviewers | Status     |
| --------------- | ----- | ------------- | --------- | ---------- |
| Everything else | `*`   | Pierre Gronau | -         | Maintained |

Status values follow the `S:` field of the Linux kernel `MAINTAINERS` file:
`Maintained`, `Odd fixes` (only bug fixes are reviewed), `Orphan` (nobody;
changes wait) and `Obsolete` (to be removed).

## Changes to this file

- A new maintainer is added by the lead, in a pull request that the new
  maintainer approves.
- When areas are defined, add a `CODEOWNERS` file with the same paths and people
  in the same pull request.
- A person who leaves is removed from both tables. An area with nobody left gets
  the status `Orphan`.
- The lead checks this file before each release.
