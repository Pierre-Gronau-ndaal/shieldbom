---
title: Client OSV.dev
type: entity
paths:
  - crates/bomscan-core/src/vuln/osv.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, osv, purl]
---

Interroge l'API OSV.dev (`https://api.osv.dev/v1/query`) pour chaque composant
que [vuln-router](vuln-router.md) envoie à OSV.

## Emplacement

`crates/bomscan-core/src/vuln/osv.rs`. Le module est `pub(crate)`, car la base
locale et le routeur réutilisent certaines de ses fonctions.

## Fonctionnement

- `query_batch(components)` renvoie les résultats et les lacunes d'analyse. Elle
  appelle `query_batch_at(url, ...)`, que les tests dirigent vers un serveur
  local.
- Délais : 10 secondes pour la connexion, 30 secondes par requête. Le client
  vient de [http-tls](http-tls.md).
- `build_query` prépare la requête :
  - elle retire le qualificatif `distro`, car OSV le lit comme un nom de version
    de distribution et répond « rien » pour les graphies qu'il ne connaît pas ;
  - elle remplace un paquet binaire Debian ou Ubuntu par son paquet source avec
    le qualificatif `upstream` (`to_source_package`) ; des noms ou versions non
    valides dans `upstream` laissent le PURL inchangé ;
  - elle n'envoie un `version` séparé que si le PURL n'en a pas, car OSV rejette
    une version aux deux endroits avec HTTP 400.
- Chaque composant est lu jusqu'à sa dernière page de résultats, dans la limite
  de `MAX_PAGES` (10). Au-delà, une lacune est enregistrée (« results
  truncated »).
- Les résultats lus avant un échec sont conservés, avec la lacune.
- Lacunes sans requête : pas de PURL, pas de version, ou OSV injoignable (voir
  la série d'échecs pour hôte injoignable dans [vuln-router](vuln-router.md)).
- `cvss_v3_base_score` calcule un score de base CVSS v3 à partir d'une chaîne de
  vecteur, pour les avis qui ne publient que le vecteur.

## Comment étendre

- Modifier la forme de la requête dans `build_query` et contrôler l'effet avec
  les tests unitaires du même fichier et avec
  `crates/bomscan-cli/tests/known_answer_live.rs` (en direct, ignoré par
  défaut).
- Conserver la règle selon laquelle un échec devient un `ScanGap` ; ne jamais
  renvoyer une liste vide pour une recherche échouée.

## Voir aussi

- [vuln-router](vuln-router.md)
- [local-database](local-database.md) (utilise la même API pour `db update`)
- [scan-completeness](../concepts/scan-completeness.md)
