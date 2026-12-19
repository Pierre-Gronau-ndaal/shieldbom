---
title: Mode hors ligne
type: concept
paths:
  - crates/bomscan-core/src/vuln/mod.rs
  - crates/bomscan-core/src/db/mod.rs
  - crates/bomscan-cli/src/main.rs
  - crates/bomscan-cli/tests/offline_db_cli.rs
status: current
verified_commit: f5af823
created: 2026-12-19
updated: 2026-12-19
tags: [offline, air-gap, db]
---

## Ce que c'est

`bomscan scan --offline` contrôle les composants uniquement par rapport à
l'instantané SQLite local, pour les hôtes sans accès au réseau.

## Utilisation dans ce projet

- `commands::scan` appelle `vuln::match_offline_with_path`, qui appelle
  `db::lookup_offline_with_path`
  ([local-database](../entities/local-database.md)). La base est `--db PATH`, ou
  `~/.bomscan/vuln.db` sans l'option ; le contrôle d'âge lit le même fichier.
- Aucune requête OSV, NVD ou CISA KEV n'est envoyée, donc `in_kev` n'est jamais
  défini.
- Le chemin hors ligne n'enregistre aucune lacune d'analyse. Un composant pour
  lequel l'instantané n'a pas de données n'est pas signalé. Le code de sortie
  n'est donc pas 2 pour une analyse hors ligne en soi ; à la place,
  `AnalysisReport::offline` vaut true, le tableau n'affiche pas « No issues
  found. » et le badge affiche « offline scan » en gris (voir
  [scan-completeness](scan-completeness.md)).
- La CLI affiche une note indiquant que seul l'instantané local a été consulté.
- Ancienneté (`db::staleness_days`) : à partir de 30 jours, l'analyse s'arrête
  avec le code de sortie 2, sauf avec `--allow-stale` ; à partir de 7 jours, un
  avertissement est affiché.
- L'instantané ne couvre que les 16 paquets de départ que récupère `db update` ;
  le [guide de l'utilisateur](../../../User_Guide.fr.md) précise qu'une analyse
  hors ligne trouve moins de vulnérabilités qu'une analyse en ligne.

### Travail sans réseau

D'après le commentaire de documentation de `db::export` :

1. Sur une machine connectée : `bomscan db update`.
2. `bomscan db export vuln-db.sqlite`.
3. Copier le fichier sur la machine sans réseau.
4. `bomscan db import vuln-db.sqlite` (validé, puis remplacé de façon atomique).

Un fichier dont la version de schéma est plus récente que celle du bomscan en
cours d'exécution est refusé ; un fichier plus ancien (bomscan 0.3.8 et
antérieur) est lu sans migration.

### Tests

`crates/bomscan-cli/tests/offline_db_cli.rs` exécute le vrai binaire avec un
`$HOME` privé : contrôle de la version du schéma, une base 0.3.8 et la
correspondance par PURL. `crates/bomscan-core/tests/db_home.rs` couvre les
points d'entrée de la bibliothèque qui dépendent de `$HOME`.

## Voir aussi

- [local-database](../entities/local-database.md)
- [cli](../entities/cli.md)
- [Guide d'administration](../../../Administrator_Guide.fr.md)
