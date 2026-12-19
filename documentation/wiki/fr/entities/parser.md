---
title: Analyseur de SBOM et contrôle des licences
type: entity
paths:
  - crates/bomscan-core/src/parser/mod.rs
  - crates/bomscan-core/src/parser/spdx.rs
  - crates/bomscan-core/src/parser/cyclonedx.rs
  - crates/bomscan-core/src/license/mod.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [parser, spdx, cyclonedx, license, fuzzing]
---

Lit un fichier SBOM et le transforme en la liste de composants, indépendante du
format, qu'utilisent toutes les étapes suivantes.

## Emplacement

- `crates/bomscan-core/src/parser/mod.rs` : le point d'entrée `parse_sbom`, la
  détection du format, le nettoyage des noms et les corps de fuzzing partagés.
- `crates/bomscan-core/src/parser/spdx.rs` : SPDX 2.3 JSON (`parse_json`) et
  Tag-Value (`parse_tag_value`).
- `crates/bomscan-core/src/parser/cyclonedx.rs` : CycloneDX JSON (`parse_json`)
  et XML (`parse_xml`), versions 1.4 à 1.7.
- `crates/bomscan-core/src/license/mod.rs` : le contrôle des licences qui
  s'exécute sur les composants analysés.

## Fonctionnement

- `parse_sbom(path) -> Result<ParsedSbom>` ouvre le fichier une seule fois et
  prend la taille depuis le descripteur ouvert, si bien que le contrôle de
  taille et la lecture voient le même fichier. Les fichiers de plus de 50 MB
  (`MAX_FILE_SIZE`) sont refusés avec `BomscanError::InputTooLarge` ;
  `read_capped` refuse aussi un fichier qui a grossi après le contrôle.
- `detect_format` regarde d'abord le nom du fichier (`.spdx.json`, `.spdx`,
  `.spdx.tv`, `.cdx.json`, `.bom.json`, `.cdx.xml`, `.bom.xml`), puis le contenu
  (`spdxVersion`, `bomFormat`, `SPDXVersion:` ou du XML qui contient
  `cyclonedx`). Pour CycloneDX, la détection choisit seulement entre JSON et
  XML ; l'analyseur lit la version de la spécification et définit le
  `SourceFormat` affiché dans les rapports.
- Plus de 100 000 composants (`MAX_COMPONENT_COUNT`) est une erreur
  (`BomscanError::TooManyComponents`).
- L'analyseur CycloneDX XML refuse toute entrée qui contient `<!DOCTYPE` ou
  `<!ENTITY` (sans tenir compte de la casse), comme défense en profondeur en
  plus de `quick-xml`, qui ne développe pas les entités.
- `sanitize_component_name` retire `../` et `..\` en boucle jusqu'à ce que le
  nom soit stable et supprime un `/` ou un `\` initial.
- `fuzz_drive` (masqué dans la documentation) contient un corps par analyseur.
  Les quatre moteurs de fuzzing et la suite proptest de totalité appellent tous
  ces corps ; chaque corps panique volontairement si un nom analysé contient
  encore une séquence de traversée (`check_sanitized`).

### Contrôle des licences

`license::check(components) -> Vec<LicenseIssue>` signale trois types de
problèmes (`crates/bomscan-core/src/models.rs`) : `CopyleftDetected`,
`UnknownLicense` et `MissingLicense`. La liste copyleft est la constante
`COPYLEFT_LICENSES` (GPL, AGPL, LGPL, MPL-2.0, EUPL-1.2, CPAL-1.0, OSL-3.0 et
les formes courtes courantes). Tout problème de licence fait terminer l'analyse
avec le code 1 (voir [data-model](data-model.md)).

## Principaux appelants

- `commands::scan` et `commands::validate` dans
  `crates/bomscan-cli/src/main.rs`.
- Les cibles de fuzzing de `crates/bomscan-core/fuzz/`,
  `crates/bomscan-core/hfuzz/` et `crates/bomscan-core/afl/`, et
  `crates/bomscan-core/tests/proptest_parser.rs`.
- Le banc d'essai `crates/bomscan-core/benches/sbom.rs`.

## Comment étendre

Pour ajouter un format de SBOM :

1. Ajouter une variante de `SourceFormat` et son texte `Display` dans
   `crates/bomscan-core/src/models.rs`.
2. La détecter dans `detect_format` et ajouter une branche de `match` dans
   `parse_sbom`.
3. Écrire la fonction d'analyse ; appeler `sanitize_component_name` sur chaque
   nom.
4. Ajouter un corps `fuzz_drive` et une enveloppe test-fuzz `tf_*`, puis une
   cible dans chaque workspace de fuzzing (voir
   [testing-strategy](../concepts/testing-strategy.md)).

## Voir aussi

- [data-model](data-model.md)
- [vuln-router](vuln-router.md)
- [testing-strategy](../concepts/testing-strategy.md)
