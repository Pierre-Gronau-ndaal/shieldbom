---
title: Routeur de vulnérabilités (OSV, NVD, KEV)
type: entity
paths:
  - crates/bomscan-core/src/vuln/mod.rs
  - crates/bomscan-core/src/vuln/kev.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, routing, dedup, kev]
---

Décide à quelle source de données chaque composant est envoyé, fusionne les
réponses et ajoute le statut CISA Known Exploited Vulnerabilities (KEV).

## Emplacement

- `crates/bomscan-core/src/vuln/mod.rs` : `match_vulnerabilities`,
  `match_offline`, l'aiguillage, la déduplication et le serveur HTTP de test.
- `crates/bomscan-core/src/vuln/kev.rs` : le client du catalogue KEV.
- Les clients des sources : [osv-client](osv-client.md) (`vuln/osv.rs`) et
  [nvd-client](nvd-client.md) (`vuln/nvd.rs`).

## Fonctionnement

`match_vulnerabilities(components, use_nvd) -> Result<MatchOutcome>`, où
`MatchOutcome` contient `vulns`, `gaps` et `unverified`.

### Aiguillage (`route`)

- Un PURL dont le type figure dans `OSV_PURL_TYPES` va à OSV : `bitnami`,
  `cargo`, `composer`, `cran`, `gem`, `golang`, `hackage`, `hex`, `maven`,
  `npm`, `nuget`, `pub`, `pypi`, `swift`.
- Un PURL de distribution ne va à OSV que pour les couples (type, espace de
  noms) de `OSV_DISTRO_NAMESPACES` : `deb/debian`, `deb/ubuntu`, `rpm/redhat`,
  `rpm/rocky-linux`, `rpm/suse`.
- L'absence de PURL, ou tout autre type de PURL (par exemple `generic`,
  `github`, `conan`, `apk`), va à la NVD.
- Un PURL Debian ou Ubuntu sans qualificatif `upstream` utilisable va à la fois
  à OSV et à la NVD, car OSV indexe ces distributions par paquet source.
- `use_nvd` (l'option `--nvd` de la CLI) envoie aussi chaque composant à la NVD.

### Hôtes injoignables

Après `UNREACHABLE_LIMIT` (3) échecs consécutifs de connexion ou de délai, une
source est abandonnée : ses composants restants deviennent des lacunes d'analyse
sans requête. Un réseau qui perd des paquets ne bloque ainsi pas une tâche de
CI.

### Déduplication (`deduplicate_vulns`)

Les résultats sont indexés par (nom du composant, identifiant CVE). Lors d'une
fusion, le score CVSS de la NVD l'emporte, la version corrigée d'OSV l'emporte,
la description la plus longue l'emporte, les plages structurées sont conservées,
et le résultat n'est `unconfirmed` que si les deux sources l'étaient. La sortie
est triée par nom de composant et identifiant CVE.

### Enrichissement KEV

`kev::fetch_kev_lookup` télécharge le flux JSON CISA KEV et définit `in_kev` et
`kev_due_date` sur les résultats correspondants. Une date d'échéance impossible
à analyser laisse la CVE dans la table (`build_lookup`). Si le catalogue ne peut
pas être chargé et qu'il y a des résultats, une lacune pour `(all components)`
avec la source `CISA KEV` est enregistrée (`kev_gap`) ; sans résultat, l'analyse
reste complète.

### Composants non vérifiés

`unverified_components` liste les paquets binaires Debian ou Ubuntu qui ont été
demandés à OSV sous un nom qu'il n'indexe peut-être pas, et qui n'avaient ni
résultat ni lacune. Ils ne changent pas le code de sortie, mais empêchent
d'annoncer un résultat « sain » (voir
[scan-completeness](../concepts/scan-completeness.md)).

### Hors ligne

`match_offline` appelle uniquement `db::lookup_offline` ; voir
[local-database](local-database.md) et
[offline-mode](../concepts/offline-mode.md).

## Comment étendre

- N'ajouter un type de PURL à `OSV_PURL_TYPES` qu'après un contrôle auprès de
  l'API OSV en ligne avec un paquet dont la vulnérabilité est connue. Le
  commentaire du code explique le coût : un type listé à tort produit de faux
  résultats sains ; un type manquant ne coûte qu'une recherche NVD plus lente.
- `test_http` (`#[cfg(test)]`) sert des réponses HTTP préparées sur `127.0.0.1`
  pour les tests des clients OSV, NVD et KEV ; voir
  [testing-strategy](../concepts/testing-strategy.md).

## Voir aussi

- [osv-client](osv-client.md)
- [nvd-client](nvd-client.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [data-model](data-model.md)
