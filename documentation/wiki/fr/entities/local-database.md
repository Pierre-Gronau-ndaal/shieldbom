---
title: Base de vulnérabilités locale
type: entity
paths:
  - crates/bomscan-core/src/db/mod.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [db, sqlite, offline, schema]
---

L'instantané SQLite de `~/.bomscan/vuln.db` que gère `bomscan db` et que lit
`scan --offline`.

## Emplacement

`crates/bomscan-core/src/db/mod.rs`. Points d'entrée publics :
`default_db_path`, `update`, `info`, `staleness_days`, `export`, `import`,
`lookup_offline`, `lookup_offline_with_path` et `SCHEMA_VERSION`.

## Fonctionnement

### Emplacement du fichier

`default_db_path` vaut `$HOME/.bomscan/vuln.db` ; la fonction échoue si `HOME`
n'est pas défini. Le répertoire est créé par [capfs](capfs.md) (`open_db_dir`).
SQLite ouvre ensuite le fichier par son chemin, car `rusqlite` ne peut pas
recevoir un `cap_std::Dir`. Chaque connexion attend un verrou jusqu'à 30
secondes (`BUSY_TIMEOUT`).

### Version 2 du schéma

La version est conservée dans `PRAGMA user_version` :

| Version | Signification                                                                   |
| ------- | ------------------------------------------------------------------------------- |
| 0       | Aucune version enregistrée : bomscan 0.3.8 et antérieur, ou un nouveau fichier. |
| 1       | Jamais écrite ; réservée à la structure sans version.                           |
| 2       | Ajoute la colonne `ranges` et la table `coverage`.                              |

Une base de version supérieure est refusée (`check_schema_version`).
`init_schema` crée ou migre le schéma en une seule transaction. Les lecteurs
(`open_db_read`) ne migrent pas : une base plus ancienne est lue telle quelle,
et `lookup_offline_with_path` utilise une valeur `ranges` vide quand la colonne
manque.

Tables : `vulnerabilities` (unique sur `id` et `purl`), `metadata` (clé et
valeur, par exemple `last_updated`) et `coverage` (une ligne par paquet de
départ : dernier succès, dernière tentative, dernière erreur).

### `update`

- Interroge OSV.dev pour chacun des 16 `SEED_PACKAGES` (paquets Cargo, PyPI,
  npm, Maven et Go), chacun jusqu'à sa dernière page de résultats, dans la
  limite de `MAX_PAGES` (10).
- Écrit les avis, les lignes de couverture et les métadonnées en une seule
  transaction (`store_update`).
- `last_updated` n'avance que si chaque paquet a été récupéré entièrement, pour
  qu'une mise à jour incomplète ne réinitialise pas le contrôle d'ancienneté.
- Renvoie `UpdateReport` ; `is_complete()` vaut false si un paquet a échoué. La
  CLI se termine alors avec le code 2.

### `info`, `staleness_days`

`info` affiche l'emplacement, les nombres et un résumé de la couverture (« N of
M fetched completely in the last attempt » et les paquets en échec).
`staleness_days` renvoie l'âge de `last_updated` en jours, ou `None`.

### `export`, `import`

- `export(output)` copie la base par une capacité sur le répertoire de sortie
  (`capfs::open_parent`, `WriteMode::Replace`).
- `import(source)` vérifie que le fichier est une base SQLite avec une version
  de schéma lisible et les tables attendues (`validate_bomscan_db`), puis
  remplace `vuln.db` de façon atomique (`capfs::replace_atomically`). Une
  analyse qui s'exécute en même temps voit l'ancien ou le nouveau fichier,
  jamais une copie partielle.

### Recherche hors ligne

- Un composant avec un PURL correspond aux lignes dont le `purl` est égal au
  PURL du paquet (en minuscules) ou commence par celui-ci suivi de `@`, `?` ou
  `#`. Ce n'est pas une correspondance de préfixe `LIKE`, donc `pkg:cargo/serde`
  ne correspond pas à `pkg:cargo/serde_json`.
- Les noms PyPI sont normalisés comme le fait PEP 503 (`match_key`).
- Seul un composant sans PURL se rabat sur le nom du paquet.
- `is_version_affected` décide ligne par ligne : une version de la liste est
  concernée ; une version dans une plage `SEMVER` ou `ECOSYSTEM` est concernée ;
  « non concernée » exige une liste de versions ou des plages `SEMVER` qui
  excluent toutes la version. Les plages `ECOSYSTEM` n'excluent jamais une
  version. Tout autre cas est signalé.
- `range_contains` parcourt les événements OSV : `introduced` ouvre, `fixed`
  ferme (exclusif), `last_affected` ferme (inclusif).

## Comment étendre

- Une modification du schéma nécessite un nouveau `SCHEMA_VERSION`, une étape de
  migration dans `init_schema` et un chemin de lecture pour les anciens fichiers
  dans `lookup_offline_with_path`.
- Les fonctions qui lisent `$HOME` sont testées dans
  `crates/bomscan-core/tests/db_home.rs` (un test par binaire, car `HOME` est
  commun à tout le processus) ; les variantes à chemin (`info_at`,
  `staleness_days_at`, `open_db_dir_in`) portent les tests unitaires.

## Voir aussi

- [offline-mode](../concepts/offline-mode.md)
- [osv-client](osv-client.md)
- [capfs](capfs.md)
- [Guide d'administration](../../../Administrator_Guide.fr.md)
