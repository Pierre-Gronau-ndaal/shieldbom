---
title: Client NVD
type: entity
paths:
  - crates/bomscan-core/src/vuln/nvd.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [vuln, nvd, cpe, rate-limit]
---

Interroge l'API CVE 2.0 de la NVD
(`https://services.nvd.nist.gov/rest/json/cves/2.0`) pour les composants
auxquels OSV ne peut pas répondre, et pour tous les composants avec `--nvd`.

## Emplacement

`crates/bomscan-core/src/vuln/nvd.rs`.

## Fonctionnement

- `query_batch(components)` lit la clé d'API dans `BOMSCAN_NVD_API_KEY` et
  l'envoie dans l'en-tête `apiKey`. Une clé vide ou non valide donne un
  avertissement et la requête part sans clé.
- Limitation du débit : 6500 ms entre les requêtes sans clé, 650 ms avec une clé
  (`DELAY_WITHOUT_KEY`, `DELAY_WITH_KEY`).
- Délais : 10 secondes pour la connexion, 60 secondes par requête.
- La requête utilise `cpeName` quand le composant a un CPE, sinon
  `keywordSearch` avec le nom du composant. Les deux sont passés comme
  paramètres de requête, si bien que des noms comme `libstdc++` sont encodés en
  pourcentage.
- Un composant sans version est une lacune et n'est pas interrogé.
- Jusqu'à `MAX_PAGES` (5) pages de résultats par composant ; au-delà, c'est une
  lacune de troncature. Une réponse 200 sans `totalResults` est une erreur, et
  non « 0 résultat ».
- Jusqu'à `MAX_ATTEMPTS` (3) par page pour les erreurs qui permettent une
  nouvelle tentative : HTTP 429, HTTP 5xx et les erreurs de transport autres que
  les erreurs de décodage. Les textes des lacunes HTTP 429 et 403 nomment
  `BOMSCAN_NVD_API_KEY`.
- Les CVE dont le `vulnStatus` est « Rejected » sont écartées (`is_rejected`).
- `affects_component` contrôle les configurations CPE par rapport à la version
  du composant avec [version](version.md) et renvoie `Confirmed`, `Unconfirmed`
  ou `NotAffected`. Les résultats `Unconfirmed` sont conservés avec
  `unconfirmed = true` : aucune donnée de configuration (fréquent pour
  « Awaiting Analysis »), ou une borne de version impossible à analyser.
- Les textes des lacunes omettent l'URL de la requête (`describe_error`), pour
  que les chaînes du SBOM ne soient pas reproduites dans les rapports.

## Comment étendre

- `query_batch_at(url, headers, delay, components)` est le point d'insertion des
  tests : les tests passent un serveur local et un délai nul.
- La correspondance des produits (`cpe_matches_component`, `best_product_match`)
  utilise `fuzzy_vendor_match` et `NVD_NAME_SUFFIXES` de
  `crates/bomscan-core/src/version.rs`.

## Voir aussi

- [vuln-router](vuln-router.md)
- [version](version.md)
- [scan-completeness](../concepts/scan-completeness.md)
