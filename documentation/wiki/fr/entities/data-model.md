---
title: Modèle de données et erreurs
type: entity
paths:
  - crates/bomscan-core/src/models.rs
  - crates/bomscan-core/src/errors.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [models, exit-codes, errors]
---

Les types partagés qui circulent de l'analyseur, par la recherche de
vulnérabilités, jusqu'aux rapports, et la règle du code de sortie.

## Emplacement

- `crates/bomscan-core/src/models.rs` : tous les types de données.
- `crates/bomscan-core/src/errors.rs` : `BomscanError`.

## Fonctionnement

- `Component` : nom, version, fournisseur, CPE, PURL, licences, empreintes et le
  `SourceFormat` d'origine. `ParsedSbom` est le format détecté plus la liste des
  composants.
- `VulnMatch` : un résultat pour un composant. Outre l'identifiant CVE, la
  sévérité, le score CVSS et la version corrigée, il porte `in_kev` et
  `kev_due_date` (CISA KEV) et `unconfirmed` (la NVD n'a pas pu confirmer que
  cette version est concernée ; voir [nvd-client](nvd-client.md)).
- `Severity::from_cvss` : 9.0 et plus donne Critical, 7.0 High, 4.0 Medium, plus
  de 0 Low, sinon None. `Unknown` est classé le plus haut.
- `VulnSource` : `Nvd`, `Osv` ou `LocalDb`.
- `AnalysisReport` : le résultat d'une analyse. À côté des résultats, il
  contient `scan_gaps`, `offline` et `unverified`, les trois champs qui décident
  si un résultat sain est fiable (voir
  [scan-completeness](../concepts/scan-completeness.md)).
- `ScanGap` : une recherche qui n'a pas produit de réponse fiable (composant,
  version, source, raison). `ScanGap::ALL_COMPONENTS` vaut `(all components)`.

### Codes de sortie

`AnalysisReport::exit_code(threshold)` :

| Code | Signification                                                            |
| ---- | ------------------------------------------------------------------------ |
| 2    | Au moins une lacune d'analyse. Prime sur tout le reste.                  |
| 1    | Un résultat au seuil ou au-dessus, ou un problème de licence quelconque. |
| 0    | Aucun des deux cas précédents.                                           |

La CLI se termine aussi avec le code 2 pour une erreur d'analyse, un SBOM sans
composant et une base hors ligne trop ancienne (voir [cli](cli.md)).

### Erreurs

`BomscanError` a huit variantes (`UnsupportedFormat`, `ParseError`,
`DatabaseError`, `NetworkError`, `FileNotFound`, `InputTooLarge`,
`TooManyComponents`, `MaliciousXml`). Leur texte `Display` fait partie de la
sortie de la CLI ; le test unitaire `display_text_is_stable` le fige.

## Comment étendre

- Un nouveau champ de `AnalysisReport` ou de `VulnMatch` absent des anciens JSON
  nécessite `#[serde(default)]`, comme `scan_gaps`, `offline`, `unverified` et
  `unconfirmed`.
- Une modification de la règle du code de sortie change le contrat de CI décrit
  dans le [guide de l'utilisateur](../../../User_Guide.fr.md) ; mettre à jour
  les deux.

## Voir aussi

- [scan-completeness](../concepts/scan-completeness.md)
- [report](report.md)
- [parser](parser.md)
