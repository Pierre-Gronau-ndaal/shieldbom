# Démarrage rapide de bomscan

Ce guide compile bomscan depuis les sources, puis lance une première
vérification et une première analyse du SBOM d'exemple fourni avec le dépôt.

## Prérequis

- Git.
- Une chaîne d'outils Rust avec Cargo. La CI utilise la chaîne stable actuelle.
  L'espace de travail ne déclare pas de version minimale de Rust.
- Un compilateur C. SQLite (intégré) et le fournisseur TLS `ring` compilent du
  code C.
- Un accès réseau à GitLab et à crates.io pour la compilation.
- Un accès réseau à `api.osv.dev`, `services.nvd.nist.gov` et `www.cisa.gov`
  pour une analyse en ligne.

Ces étapes ne demandent pas de droits d'administrateur.

## Installation

1. Cloner le dépôt et aller dans le répertoire :

   ```bash
   git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
   cd ndaal_public_bomscan
   ```

2. Compiler le binaire `bomscan` :

   ```bash
   cargo build --release --locked -p bomscan
   ```

   La compilation écrit le binaire dans `target/release/bomscan`.

### Autres méthodes d'installation

Les premiers pas utilisent le SBOM d'exemple du dépôt cloné : cloner aussi le
dépôt avec l'une de ces méthodes. Exécuter ensuite `bomscan` au lieu de
`./target/release/bomscan`.

- Installer depuis crates.io. Cargo compile le binaire depuis les sources :

  ```bash
  cargo install bomscan --locked
  ```

- Installer le binaire précompilé de la
  [release GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases)
  avec [cargo-binstall](https://github.com/cargo-bins/cargo-binstall) :

  ```bash
  cargo binstall bomscan
  ```

- Télécharger le binaire précompilé depuis la release GitLab et le vérifier avec
  `bomscan-0.3.6-SHA256SUMS.txt` et `sha256sum -c` (Linux) ou `shasum -a 256 -c`
  (macOS). La section Installation du README donne les commandes.

## Vérifier l'installation

Afficher la version :

```bash
./target/release/bomscan --version
```

La commande affiche le nom et la version, par exemple `bomscan 0.3.6`.

## Premiers pas

1. Vérifier le SBOM d'exemple. Cette étape n'utilise pas le réseau :

   ```bash
   ./target/release/bomscan validate examples/smart-gateway-firmware.spdx.json
   ```

   La commande affiche `Valid SPDX 2.3 (JSON) with 9 components`.

2. Analyser le SBOM d'exemple. Cette étape utilise le réseau :

   ```bash
   ./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json
   ```

   La commande affiche les vulnérabilités et les problèmes de licences dans un
   tableau. L'exemple contient des composants aux vulnérabilités connues : la
   commande se termine donc avec le code de sortie 1. Le code de sortie 2
   signifie qu'une requête a échoué et que l'analyse est incomplète.

3. Écrire le résultat au format JSON dans un fichier :

   ```bash
   ./target/release/bomscan scan examples/smart-gateway-firmware.spdx.json --format json > scan.json
   ```

## Configuration

Sans clé d'API NVD, chaque requête NVD prend environ 6,5 secondes par composant.
Pour les accélérer, définir la clé avant l'analyse :

```bash
export BOMSCAN_NVD_API_KEY="<your-nvd-api-key>"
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

Pour retirer le logiciel, supprimer le répertoire cloné `ndaal_public_bomscan`.
Si l'installation a utilisé `cargo install` ou `cargo binstall`, exécuter aussi
`cargo uninstall bomscan`.

`bomscan db update` écrit la base locale de vulnérabilités dans
`~/.bomscan/vuln.db`. Supprimer le clone ne supprime pas ce fichier.

> **AVIS :** La commande suivante supprime la base locale de vulnérabilités. Les
> analyses hors ligne ne sont plus possibles avant une nouvelle exécution de
> `bomscan db update` ou de `bomscan db import`.

```bash
rm -r ~/.bomscan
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
  où obtenir une clé pour `BOMSCAN_NVD_API_KEY`.
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog) :
  le catalogue téléchargé par l'analyse.
- [README.md](README.md), [REFERENCE.md](REFERENCE.md),
  [Guide utilisateur](documentation/User_Guide.md),
  [Guide d'administration](documentation/Administrator_Guide.md) et
  [Guide de dépannage](documentation/Troubleshooting_Guide.md) : les documents
  bomscan associés.
