---
title: capfs (écritures de fichiers par capacités)
type: entity
paths:
  - crates/bomscan-core/src/capfs.rs
  - crates/bomscan-core/tests/capfs_boundary.rs
  - crates/bomscan-core/tests/test_path_security.rs
  - crates/bomscan-cli/tests/capfs_cli.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [security, cap-std, filesystem]
---

Chaque fichier qu'écrit bomscan passe par un `cap_std::fs::Dir`. Un composant
`..`, un chemin absolu ou un lien symbolique qui mène hors du répertoire est
donc refusé au lieu d'être suivi.

## Emplacement

`crates/bomscan-core/src/capfs.rs`.

## Fonctionnement

- `open_ambient_dir(path)` est la frontière de confiance et la seule fonction
  qui appelle `cap_std::ambient_authority`. Elle est appelée avec un répertoire
  nommé par l'utilisateur, le répertoire courant (`init`) ou `$HOME` (le cache
  de la base).
- `split_output_path(path)` sépare un chemin de sortie de la ligne de commande
  en répertoire parent et nom de fichier, sans toucher au système de fichiers.
  Le nom est un seul composant normal ; `.`, `..`, les racines et les chemins
  vides sont refusés.
- `open_parent(path)` combine les deux.
- `write_from(dir, name, src, mode)` et `write_bytes(...)` écrivent et
  synchronisent un fichier. `WriteMode::CreateNew` échoue sur un fichier
  existant en un seul appel système ; `WriteMode::Replace` tronque le fichier.
- `replace_atomically(dir, name, src)` écrit un `cap_tempfile::TempFile`, le
  synchronise et le renomme par-dessus `name`.

### Utilisateurs

| Appelant                 | Appel                                    |
| ------------------------ | ---------------------------------------- |
| `bomscan init`           | `CreateNew`, ou `Replace` avec `--force` |
| `scan --badge`           | `open_parent`, `Replace`                 |
| `db export`              | `open_parent`, `Replace`                 |
| `db import`              | `replace_atomically` dans `~/.bomscan`   |
| création de `~/.bomscan` | `open_db_dir_in`                         |

Non couvert : SQLite ouvre `vuln.db` par son chemin, et le SBOM donné sur la
ligne de commande est lu avec l'autorité ambiante.

## Comment étendre

- Un nouveau code qui écrit un fichier doit recevoir un `&Dir` et utiliser ces
  fonctions.
- `crates/bomscan-core/tests/capfs_boundary.rs` est un contrôle sur chaque
  `crates/*/src/**/*.rs` : `std::fs` uniquement sur les lignes portant un
  commentaire `// allow-std-fs: <reason>`, aucune fonction d'écriture ambiante,
  et `ambient_authority` uniquement dans `capfs.rs`.
- Vecteurs de régression : `crates/bomscan-core/tests/test_path_security.rs`,
  les cas de bout en bout de `crates/bomscan-cli/tests/capfs_cli.rs` et la cible
  de fuzzing `crates/bomscan-core/fuzz/fuzz_targets/fuzz_output_path.rs`.

## Voir aussi

- [local-database](local-database.md)
- [report](report.md)
- [cli](cli.md)
