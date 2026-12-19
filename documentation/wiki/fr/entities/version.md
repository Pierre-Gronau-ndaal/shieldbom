---
title: Comparateur de versions
type: entity
paths:
  - crates/bomscan-core/src/version.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [version, semver, cpe, kani]
---

Analyse et ordonne les chaînes de version trouvées dans les SBOM et les avis, et
fait correspondre les noms de fournisseur et de produit CPE.

## Emplacement

`crates/bomscan-core/src/version.rs`.

## Fonctionnement

- `SemVer::parse(input) -> Option<SemVer>` accepte `1.2.3`, les préversions
  (`1.2.3-alpha.1`, `1.2.3-rc1`), les formes courtes (`1.2` vaut `1.2.0`, `1`
  vaut `1.0.0`), les versions à lettre d'OpenSSL
  (`1.0.1 < 1.0.1a < 1.0.1z < 1.0.1za < 1.0.2`) et un quatrième segment
  (`1.2.3.4`, fréquent dans les micrologiciels ; `1.2.3` est égal à `1.2.3.0`).
- L'égalité suit l'ordre : `a == b` exactement quand `a.cmp(b)` vaut `Equal`.
- `VersionRange::from_nvd` construit une plage à partir des quatre bornes de la
  NVD. Une borne présente mais impossible à analyser définit `unparsed`, pour
  que la plage ne soit pas élargie en l'ignorant. Le commentaire du code en
  consigne la raison : v0.3.2 signalait Heartbleed sur OpenSSL 3.0.8.
- `fuzzy_vendor_match` compare les noms de fournisseur CPE et de composant après
  avoir retiré `NVD_NAME_SUFFIXES` (`_project`, `_software_foundation`,
  `_developers`, `_team`, `_org`). Un nom vide ne correspond jamais.
- `parse_cpe_parts` découpe une chaîne CPE en `CpeParts`.

## Principaux appelants

- [nvd-client](nvd-client.md) : contrôles des CPE et des plages.
- [local-database](local-database.md) : `range_contains` et
  `is_version_affected` dans la recherche hors ligne.

## Comment étendre

- Les preuves Kani se trouvent dans le module `proofs`, sous `#[cfg(kani)]`, à
  la fin du fichier ; les exécuter avec `cargo kani -p bomscan-core`.
- Tests de propriétés : `crates/bomscan-core/tests/proptest_version.rs` (ordre
  total, analyse qui ne panique jamais, plages cohérentes avec l'ordre,
  correspondance symétrique des fournisseurs).
- Miri exécute les tests unitaires `version::` dans le workflow Deep testing.
- Une nouvelle graphie de version nécessite un test unitaire, un cas proptest si
  elle change l'ordre, et un contrôle que les harnais Kani tiennent toujours.

## Voir aussi

- [nvd-client](nvd-client.md)
- [testing-strategy](../concepts/testing-strategy.md)
