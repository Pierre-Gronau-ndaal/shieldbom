---
title: Sortie des rapports et badge
type: entity
paths:
  - crates/bomscan-core/src/report/mod.rs
  - crates/bomscan-core/src/report/sarif.rs
  - crates/bomscan-core/src/report/html.rs
  - crates/bomscan-core/src/report/cra.rs
  - crates/bomscan-core/src/report/badge.rs
  - crates/bomscan-core/src/report/template.html
  - crates/bomscan-core/src/report/cra_template.html
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [report, sarif, html, cra, badge]
---

Produit un `AnalysisReport` dans l'un des cinq formats et écrit le badge SVG
facultatif.

## Emplacement

- `crates/bomscan-core/src/report/mod.rs` : `OutputFormat`, `ProductMetadata`,
  `render`, `render_with_product`, `write_report`, la sortie en tableau et en
  JSON, et des fonctions de texte.
- `report/sarif.rs` : SARIF 2.1.0 (`to_sarif_string`).
- `report/html.rs` avec `template.html` : le rapport HTML (Tera).
- `report/cra.rs` avec `cra_template.html` : le rapport EU CRA (Tera).
- `report/badge.rs` : le badge SVG de style shields.io.

## Fonctionnement

- `OutputFormat` : `Table` (par défaut), `Json`, `Sarif`, `Html`, `Cra`. Avec la
  fonctionnalité `cli`, il dérive `clap::ValueEnum`.
- `render_with_product` passe stdout et stderr à
  `write_report(out, err, report, format, product)`. Les tests passent des
  tampons.
- Le rapport va dans `out`. Le texte `DISCLAIMER` va dans `err` pour tous les
  formats sauf le tableau, qui l'affiche lui-même. JSON et SARIF restent ainsi
  analysables sur stdout.
- `can_claim_no_issues` n'autorise « No issues found. » que pour une analyse
  complète, en ligne, entièrement vérifiée, sans résultat ni problème de
  licence.
- Sécurité du terminal : `strip_ansi` retire les séquences d'échappement des
  chaînes du SBOM ; `single_line` remplace les caractères de contrôle ;
  `format_scan_gap` construit une description de lacune sur une ligne.
- Jusqu'à `MAX_LISTED_GAPS` (50) lacunes sont listées ; les autres sont
  comptées. SARIF signale les lacunes comme notifications `error` et les
  composants non vérifiés comme une notification `warning`
  (`gap_notifications`).
- `ProductMetadata` porte l'identification du produit CRA venant de la CLI
  (`--product-name`, `--product-version`, `--manufacturer`, `--support-period`,
  `--update-mechanism`). `missing_identification` nomme les trois premières
  quand elles sont vides ; le rapport contient alors des espaces réservés
  explicites.

### Badge

`write_badge(report, path)` écrit par [capfs](capfs.md) (`open_parent`,
`WriteMode::Replace`). `generate_badge_svg` choisit, dans l'ordre : « scan
incomplete » en gris, « N critical » en rouge, « N high » en orange, « N vulns »
en jaune, « offline scan » en gris, « 0 vulns (unverified) » en gris, « 0
vulns » en vert.

## Comment étendre

- Un nouveau format : ajouter une variante de `OutputFormat` et une branche de
  `match` dans `write_report`. Décider où va l'avertissement.
- Tout nouvel endroit qui affiche le résultat doit respecter
  [scan-completeness](../concepts/scan-completeness.md) : aucune sortie saine ou
  verte pour une analyse incomplète, hors ligne ou non vérifiée.
- La suite Playwright de `test/playwright/` affiche les rapports HTML et CRA
  dans un navigateur.

## Voir aussi

- [data-model](data-model.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [REFERENCE.md](../../../../REFERENCE.md)
