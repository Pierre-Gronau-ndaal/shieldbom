# Démarrage rapide de ShieldBOM

Ce guide compile ShieldBOM depuis les sources, puis lance une première
vérification et une première analyse du SBOM d'exemple fourni avec le dépôt.

## Prérequis

- Git.
- Une chaîne d'outils Rust avec Cargo. La CI utilise la chaîne stable actuelle.
  L'espace de travail ne déclare pas de version minimale de Rust.
- Un compilateur C. SQLite (intégré) et le fournisseur TLS `ring` compilent du
  code C.
- Un accès réseau à GitHub et à crates.io pour la compilation.
- Un accès réseau à `api.osv.dev`, `services.nvd.nist.gov` et `www.cisa.gov`
  pour une analyse en ligne.

Ces étapes ne demandent pas de droits d'administrateur.

## Installation

1. Cloner le dépôt et aller dans le répertoire :

   ```bash
   git clone https://github.com/Pierre-Gronau-ndaal/shieldbom.git
   cd shieldbom
   ```

2. Compiler le binaire `shieldbom` :

   ```bash
   cargo build --release --locked -p shieldbom
   ```

   La compilation écrit le binaire dans `target/release/shieldbom`.

## Vérifier l'installation

Afficher la version :

```bash
./target/release/shieldbom --version
```

La commande affiche le nom et la version, par exemple `shieldbom 0.3.5`.

## Premiers pas

1. Vérifier le SBOM d'exemple. Cette étape n'utilise pas le réseau :

   ```bash
   ./target/release/shieldbom validate examples/smart-gateway-firmware.spdx.json
   ```

   La commande affiche `Valid SPDX 2.3 (JSON) with 9 components`.

2. Analyser le SBOM d'exemple. Cette étape utilise le réseau :

   ```bash
   ./target/release/shieldbom scan examples/smart-gateway-firmware.spdx.json
   ```

   La commande affiche les vulnérabilités et les problèmes de licences dans un
   tableau. L'exemple contient des composants aux vulnérabilités connues : la
   commande se termine donc avec le code de sortie 1. Le code de sortie 2
   signifie qu'une requête a échoué et que l'analyse est incomplète.

3. Écrire le résultat au format JSON dans un fichier :

   ```bash
   ./target/release/shieldbom scan examples/smart-gateway-firmware.spdx.json --format json > scan.json
   ```

## Configuration

Sans clé d'API NVD, chaque requête NVD prend environ 6,5 secondes par composant.
Pour les accélérer, définir la clé avant l'analyse :

```bash
export SHIELDBOM_NVD_API_KEY="<your-nvd-api-key>"
```

Remplacer `<your-nvd-api-key>` par la clé envoyée par NVD.

## Étapes suivantes

- [README.md](README.md) : fonctionnalités, formats de sortie et analyses hors
  ligne.
- [Guide utilisateur](documentation/User_Guide.md) : analyses, rapports et usage
  en CI.
- [Guide d'administration](documentation/Administrator_Guide.md) : installation,
  base de données et serveur.
- [Guide de dépannage](documentation/Troubleshooting_Guide.md) : pannes
  courantes.
- [REFERENCE.md](REFERENCE.md) : toutes les commandes, options et codes de
  sortie.

## Désinstallation

Pour retirer le logiciel, supprimer le répertoire cloné `shieldbom`.

`shieldbom db update` écrit la base locale de vulnérabilités dans
`~/.shieldbom/vuln.db`. Supprimer le clone ne supprime pas ce fichier.

> **AVIS :** La commande suivante supprime la base locale de vulnérabilités. Les
> analyses hors ligne ne sont plus possibles avant une nouvelle exécution de
> `shieldbom db update` ou de `shieldbom db import`.

```bash
rm -r ~/.shieldbom
```

## Références

- [Install Rust](https://www.rust-lang.org/tools/install) : le guide officiel
  d'installation de Rust et de Cargo.
- [cargo build](https://doc.rust-lang.org/cargo/commands/cargo-build.html) : la
  référence de la commande Cargo pour l'étape de compilation.
- [Documentation de Git](https://git-scm.com/doc) : la référence de `git clone`.
- [Spécification SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/) : le format
  du SBOM d'exemple.
- [API d'OSV.dev](https://google.github.io/osv.dev/api/) : l'API de
  vulnérabilités interrogée par l'analyse.
- [NVD CVE API 2.0](https://nvd.nist.gov/developers/vulnerabilities) : l'API de
  NVD interrogée par l'analyse.
- [Demande de clé d'API NVD](https://nvd.nist.gov/developers/request-an-api-key) :
  où obtenir une clé pour `SHIELDBOM_NVD_API_KEY`.
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog) :
  le catalogue téléchargé par l'analyse.
- [README.md](README.md), [REFERENCE.md](REFERENCE.md),
  [Guide utilisateur](documentation/User_Guide.md),
  [Guide d'administration](documentation/Administrator_Guide.md) et
  [Guide de dépannage](documentation/Troubleshooting_Guide.md) : les documents
  ShieldBOM associés.
