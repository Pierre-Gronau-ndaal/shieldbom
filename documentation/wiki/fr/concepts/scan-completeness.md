---
title: Exhaustivité de l'analyse et lacunes d'analyse
type: concept
paths:
  - crates/bomscan-core/src/models.rs
  - crates/bomscan-core/src/vuln/mod.rs
  - crates/bomscan-core/src/vuln/osv.rs
  - crates/bomscan-core/src/vuln/nvd.rs
  - crates/bomscan-core/src/report/mod.rs
  - crates/bomscan-core/src/report/badge.rs
  - crates/bomscan-core/src/report/sarif.rs
  - crates/bomscan-cli/src/main.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [completeness, scan-gap, exit-codes]
---

## Ce que c'est

Un analyseur de vulnérabilités qui annonce « 0 vulnérabilité » après une
recherche échouée donne une fausse assurance. bomscan traite chaque recherche
qui n'a pas donné de réponse complète et analysée comme une lacune enregistrée,
et ne présente jamais comme sain un résultat qui contient une lacune.

## Utilisation dans ce projet

Trois signaux sur `AnalysisReport` (`crates/bomscan-core/src/models.rs`) :

| Signal       | Défini quand                                                                 | Effet sur le code de sortie |
| ------------ | ---------------------------------------------------------------------------- | --------------------------- |
| `scan_gaps`  | Une recherche a échoué, a été tronquée ou n'était pas possible.              | Code de sortie 2            |
| `unverified` | Un paquet binaire Debian/Ubuntu n'avait ni résultat ni nom de paquet source. | Aucun                       |
| `offline`    | L'analyse n'a utilisé que la base locale.                                    | Aucun                       |

Chacun des trois empêche d'annoncer un résultat sain : le tableau n'affiche pas
« No issues found. » (`can_claim_no_issues` dans `report/mod.rs`) et le badge
n'est pas vert (`generate_badge_svg` dans `report/badge.rs`).

Indépendamment de ces signaux, un résultat isolé peut être `unconfirmed` : la
NVD n'a pas pu confirmer que cette version est concernée. Il reste dans le
rapport et est compté dans `AnalysisStats::unconfirmed`.

### Origine des lacunes

- OSV ([osv-client](../entities/osv-client.md)) : pas de PURL, pas de version,
  erreur HTTP, réponse illisible, plus de 10 pages de résultats, hôte
  injoignable.
- NVD ([nvd-client](../entities/nvd-client.md)) : pas de version, erreur HTTP
  après les nouvelles tentatives, plus de 5 pages de résultats, une réponse sans
  `totalResults`, hôte injoignable.
- Après 3 échecs consécutifs pour hôte injoignable, une source est abandonnée et
  ses autres composants deviennent des lacunes sans requête
  ([vuln-router](../entities/vuln-router.md)).
- CISA KEV : une seule lacune `(all components)`, uniquement si le catalogue a
  échoué et qu'il y a des résultats.

Les résultats lus avant un échec sont conservés à côté de la lacune, pour qu'une
réponse partielle ne puisse pas masquer une CVE connue.

### Comment les sorties le montrent

- CLI : « Warning: SCAN INCOMPLETE » sur stderr avec jusqu'à 10 lacunes
  (`warn_scan_gaps` dans `crates/bomscan-cli/src/main.rs`), code de sortie 2.
- SARIF : une notification `error` par lacune, jusqu'à 50, plus un compte ; un
  `warning` pour les composants non vérifiés.
- Badge : « scan incomplete », « offline scan » ou « 0 vulns (unverified) » en
  gris.

`db update` suit la même règle : une mise à jour incomplète se termine avec le
code 2 et laisse `last_updated` inchangé
([local-database](../entities/local-database.md)).

## Voir aussi

- [data-model](../entities/data-model.md)
- [offline-mode](offline-mode.md)
- [report](../entities/report.md)
- [Guide de dépannage](../../../Troubleshooting_Guide.fr.md)
