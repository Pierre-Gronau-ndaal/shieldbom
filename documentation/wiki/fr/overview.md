# Vue d'ensemble

## Ce que fait ce projet

bomscan est un analyseur de vulnérabilités de SBOM en ligne de commande pour les
logiciels embarqués et IoT. Il lit un fichier SPDX 2.3 ou CycloneDX 1.4 à 1.7,
recherche chaque composant dans OSV.dev et la NVD, marque les résultats qui
figurent dans le catalogue CISA Known Exploited Vulnerabilities, contrôle les
licences et écrit un rapport en tableau, JSON, SARIF, HTML ou EU CRA. Le code de
sortie est destiné aux pipelines de CI. bomscan est un fork de ShieldBOM (voir
les descriptions de paquet dans `crates/*/Cargo.toml`).

La règle centrale de la conception : un résultat qui n'a pas pu être contrôlé
entièrement n'est jamais présenté comme sain (voir
[scan-completeness](concepts/scan-completeness.md)).

## L'architecture en bref

Une analyse, dans l'ordre (`commands::scan` dans
`crates/bomscan-cli/src/main.rs`) :

1. [parser](entities/parser.md) transforme le fichier en une liste de valeurs
   `Component` ([data-model](entities/data-model.md)).
2. [vuln-router](entities/vuln-router.md) envoie chaque composant à
   [osv-client](entities/osv-client.md), à [nvd-client](entities/nvd-client.md)
   ou aux deux, fusionne les résultats et ajoute le statut KEV. Avec
   `--offline`, la [local-database](entities/local-database.md) répond à la
   place (voir [offline-mode](concepts/offline-mode.md)).
3. Le contrôle des licences s'exécute sur les mêmes composants.
4. [report](entities/report.md) produit l'`AnalysisReport` ; le code de sortie
   vient de `AnalysisReport::exit_code`.

Éléments transversaux :

- [http-tls](entities/http-tls.md) : chaque client sortant utilise rustls avec
  *ring* et les racines Mozilla intégrées.
- [capfs](entities/capfs.md) : chaque écriture de fichier passe par une capacité
  de répertoire `cap_std`.
- [version](entities/version.md) : analyse des versions et contrôle des plages
  pour la correspondance.
- [self-update](entities/self-update.md) : `--check-update` et `--self-update`
  auprès de l'hôte de publication GitLab.
- [server](entities/server.md) : une API facultative qui stocke les résultats
  d'analyse envoyés (`scan --sync`).

Les trois crates : `bomscan-core` (bibliothèque), `bomscan-cli` (paquet
`bomscan`, binaire et bibliothèque `bomscan_cli`) et `bomscan-server` (non
publiée). Voir [codemap](codemap.md).

## Par où commencer

- Pour utiliser bomscan : [LISEZMOI.md](../../../LISEZMOI.md),
  [DEMARRAGE-RAPIDE.md](../../../DEMARRAGE-RAPIDE.md) et le
  [guide de l'utilisateur](../../User_Guide.fr.md).
- Pour l'exploiter en production ou sans réseau : le
  [guide d'administration](../../Administrator_Guide.fr.md).
- Pour modifier le code : le
  [guide du développeur](../../Developer_Guide.fr.md),
  [CONTRIBUTING.md](../../../CONTRIBUTING.md), puis [codemap](codemap.md) et
  [testing-strategy](concepts/testing-strategy.md).
- Pour les décisions d'architecture :
  [arc42](../../arc42/en/01-introduction-and-goals.md) et le
  [modèle de menaces](../../threat-model/stride.md).
- Pour les options et les formats : [REFERENCE.md](../../../REFERENCE.md) ; pour
  les problèmes : le [guide de dépannage](../../Troubleshooting_Guide.fr.md).
