# Glossaire

**Analyse hors ligne** : `scan --offline`, base locale uniquement ; voir
[offline-mode](concepts/offline-mode.md).

**Autorité ambiante** : le droit d'un processus d'ouvrir n'importe quel chemin.
bomscan ne l'utilise que dans `capfs::open_ambient_dir` ; voir
[capfs](entities/capfs.md).

**CISA KEV** : le catalogue Known Exploited Vulnerabilities de la CISA
américaine. Les résultats qui y figurent reçoivent `in_kev` et une date
d'échéance ; voir [vuln-router](entities/vuln-router.md).

**Composant non vérifié** : un paquet binaire Debian/Ubuntu sans résultat et
sans nom de paquet source ; voir
[scan-completeness](concepts/scan-completeness.md).

**CPE** : Common Platform Enumeration, le schéma de nommage des produits
qu'utilise la NVD ; voir [nvd-client](entities/nvd-client.md).

**CRA** : le Cyber Resilience Act de l'UE. `--format cra` écrit un rapport CRA ;
voir [report](entities/report.md).

**CycloneDX** : un standard de SBOM ; bomscan lit les versions 1.4 à 1.7 en JSON
et en XML ; voir [parser](entities/parser.md).

**fuzz_drive** : les corps de fuzzing partagés dans `parser/mod.rs` ; voir
[parser](entities/parser.md).

**Kani** : un vérificateur de modèles pour Rust ; preuves pour `version.rs` ;
voir [version](entities/version.md).

**Lacune d'analyse** : une recherche qui n'a pas donné de réponse fiable
(`ScanGap`) ; elle fait passer le code de sortie à 2 ; voir
[scan-completeness](concepts/scan-completeness.md).

**NVD** : la National Vulnerability Database américaine ; voir
[nvd-client](entities/nvd-client.md).

**OSV.dev** : la base de données et l'API Open Source Vulnerabilities ; voir
[osv-client](entities/osv-client.md).

**Paquets de départ** : les 16 paquets que récupère `db update` ; voir
[local-database](entities/local-database.md).

**PURL** : Package URL (`pkg:type/namespace/name@version?qualifiers`), utilisé
pour aiguiller un composant ; voir [vuln-router](entities/vuln-router.md).

**Qualificatif `upstream`** : le qualificatif PURL qui nomme le paquet source
Debian ; voir [osv-client](entities/osv-client.md).

**Résultat non confirmé** : un résultat que la NVD n'a pas pu confirmer pour
cette version (`VulnMatch::unconfirmed`) ; voir
[nvd-client](entities/nvd-client.md).

**SARIF** : Static Analysis Results Interchange Format 2.1.0 ; voir
[report](entities/report.md).

**SBOM** : Software Bill of Materials (nomenclature logicielle).

**SPDX** : un standard de SBOM ; bomscan lit SPDX 2.3 en JSON et en Tag-Value ;
voir [parser](entities/parser.md).

**Tests approfondis** : le workflow nocturne
`.github/workflows/deep-testing.yml` ; voir
[testing-strategy](concepts/testing-strategy.md).

**Travail sans réseau** : le transfert de la base locale vers un hôte sans
réseau avec `db export` et `db import` ; voir
[offline-mode](concepts/offline-mode.md).

**Version du schéma** : la version de structure de la base locale dans
`PRAGMA user_version`, actuellement 2 ; voir
[local-database](entities/local-database.md).
