# ShieldBOM

[English](README.md) · [Deutsch](LIESMICH.md) · [Français](LISEZMOI.md) ·
[Español](LEEME.md) · [Italiano](LEGGIMI.md)

ShieldBOM est un analyseur de vulnérabilités de SBOM et un vérificateur de
licences en ligne de commande, destiné aux équipes qui livrent des logiciels
embarqués et IoT.

[![CI](https://github.com/Pierre-Gronau-ndaal/shieldbom/actions/workflows/ci.yml/badge.svg)](https://github.com/Pierre-Gronau-ndaal/shieldbom/actions/workflows/ci.yml)
[![Licence](https://img.shields.io/github/license/Pierre-Gronau-ndaal/shieldbom)](https://github.com/Pierre-Gronau-ndaal/shieldbom/blob/master/LICENSE)

![Démonstration de ShieldBOM : analyse d'un SBOM d'exemple dans un terminal](assets/demo.gif)

ShieldBOM lit les fichiers SBOM (SPDX, CycloneDX), compare les composants aux
vulnérabilités connues et détecte les conflits de licences. C'est un binaire
unique. Il est conçu pour les équipes embarqué et IoT qui travaillent avec des
chaînes d'approvisionnement C/C++, des dépendances compilées en croisé et des
environnements de compilation isolés du réseau.

Ce dépôt est un fork de
[kazu11max17/shieldbom](https://github.com/kazu11max17/shieldbom) de Kazuma
Koga.

## Fonctionnalités

- **Analyse des SBOM** : SPDX 2.3 (JSON, tag-value) et CycloneDX 1.4 à 1.7
  (JSON, XML).
- **Recherche de vulnérabilités** : OSV.dev par PURL, NVD par CPE ou par mot
  clé, avec la sévérité CVSS et le catalogue CISA KEV. Lors d'une analyse en
  ligne, une requête qui a échoué ou qui était impossible est signalée comme
  telle, jamais comme « aucune vulnérabilité ».
- **Détection des conflits de licences** : signale les combinaisons
  incompatibles connues, par exemple GPL-3.0 avec du code propriétaire.
- **Formats de sortie** : tableau dans le terminal, JSON, SARIF 2.1.0, HTML et
  un rapport de préparation au CRA de l'UE.
- **Mode hors ligne** : analyse à partir d'un instantané local de la base de
  données. Une analyse hors ligne couvre moins qu'une analyse en ligne (voir
  « Analyses en ligne et hors ligne » dans « Utilisation »).
- **Binaire unique** : le workflow de publication produit des archives pour
  Linux, macOS et Windows.
- **Codes de sortie pour la CI** : un code de sortie non nul fait échouer le
  build quand des résultats atteignent ou dépassent le seuil de sévérité.

### Formats de SBOM pris en charge

| Norme     | Versions           | Types de fichiers                 |
| --------- | ------------------ | --------------------------------- |
| SPDX      | 2.3                | `.spdx.json`, `.spdx` (tag-value) |
| CycloneDX | 1.4, 1.5, 1.6, 1.7 | `.cdx.json`, `.cdx.xml`           |

Pour chaque composant CycloneDX de premier niveau, ShieldBOM lit le nom, la
version, le purl, le CPE, le fournisseur, les licences et (en JSON seulement)
les empreintes. Les composants imbriqués et `metadata.component` ne sont pas
encore lus. Les autres champs, y compris ceux ajoutés dans CycloneDX 1.6 et 1.7,
sont ignorés. En CycloneDX XML, les expressions de licence (`<expression>`, et
`<expression-detailed>` ajouté en 1.7) ne sont pas encore lues : les licences
écrites ainsi sont signalées comme manquantes et ne sont pas vérifiées. Un
fichier CycloneDX dont la version manque ou ne figure pas dans le tableau est lu
de la même façon et affiché comme « CycloneDX 1.4 ».

### Pourquoi ShieldBOM

La plupart des outils SCA sont conçus pour les applications web et les
écosystèmes de conteneurs. Le logiciel embarqué présente d'autres lacunes :

- **Les chaînes d'approvisionnement C/C++ sont peu visibles.** Conan et vcpkg
  prennent mal en charge les SBOM, les binaires des fournisseurs arrivent sans
  métadonnées, et la plupart des outils attendent des arbres de dépendances npm,
  pip ou Maven.
- **Les environnements isolés sont courants.** Les serveurs de build d'usine,
  les systèmes de CI automobiles et les environnements classifiés ne peuvent pas
  interroger une API cloud à chaque build.
- **Le coût est un obstacle.** Les outils commerciaux qui couvrent vraiment
  l'embarqué sont tarifés pour les grandes entreprises. ShieldBOM est libre et
  open source.

## Installation

### Compilation depuis les sources

Prérequis :

- Git.
- Une chaîne d'outils Rust avec Cargo. La CI compile avec la chaîne stable
  actuelle ; l'espace de travail ne déclare pas de version minimale de Rust.
- Un compilateur C. SQLite (intégré) et le fournisseur TLS `ring` compilent du
  code C.

```bash
git clone https://github.com/Pierre-Gronau-ndaal/shieldbom.git
cd shieldbom
cargo build --release --locked -p shieldbom
./target/release/shieldbom --version
```

Le binaire se trouve dans `target/release/shieldbom`. Pour le copier dans
`$HOME/.cargo/bin`, exécuter cette commande depuis le même répertoire :

```bash
cargo install --locked --path crates/shieldbom-cli
```

### Depuis crates.io

Le projet amont publie la CLI sur crates.io sous le nom `shieldbom`. Ce paquet
est compilé à partir du dépôt amont, pas de ce fork : sa version et son contenu
peuvent donc différer de cette branche.

```bash
cargo install shieldbom --locked
```

### Binaires précompilés et `cargo binstall`

Ce fork ne publie aucune release GitHub : il n'y a donc pas d'archive
précompilée à télécharger, et `cargo binstall` n'a rien à y récupérer. Le
workflow de publication (`.github/workflows/release.yml`) produit des archives
quand une étiquette `v*` est poussée, pour les cibles listées dans
« Compatibilité ». Il ne publie ni sommes de contrôle ni signatures, et le crate
n'a pas de section `[package.metadata.binstall]`.

## Démarrage rapide

Valider et analyser le SBOM d'exemple fourni avec le dépôt. Exécuter ces
commandes depuis la racine du dépôt, après la compilation :

```bash
./target/release/shieldbom validate examples/smart-gateway-firmware.spdx.json
./target/release/shieldbom scan examples/smart-gateway-firmware.spdx.json
```

L'analyse interroge OSV.dev, NVD et le catalogue CISA KEV : elle a donc besoin
d'un accès réseau. Pour un premier essai pas à pas, voir
[QUICKSTART.md](QUICKSTART.md).

Exemple de sortie, abrégé :

```text
$ shieldbom scan examples/smart-gateway-firmware.spdx.json

ShieldBOM Scan Results
File: examples/smart-gateway-firmware.spdx.json
Format: SPDX 2.3 (JSON)
Components: 9

  15 Critical  43 High  44 Medium  7 Low
  21 of the 114 findings are unconfirmed (it could not be confirmed from NVD's data whether this version is affected); check whether they apply.

Vulnerabilities
--------------------------------------------------------------------------------
  [LOW] CVE-2025-46394 busybox @ 1.36.0
    In tar in BusyBox through 1.37.0, a TAR archive can have filenames hidden from a listing through the...
  [MEDIUM] CVE-2025-60876 busybox @ 1.36.0
    BusyBox wget thru 1.3.7 accepted raw CR (0x0D)/LF (0x0A) and other C0 control bytes in the HTTP requ...
  ...

License Issues
--------------------------------------------------------------------------------
  [Copyleft] busybox @ 1.36.0 - Copyleft license 'GPL-2.0-only' detected
             - may conflict with proprietary distribution
```

Cette analyse a produit 114 résultats en novembre 2026 : les 109 comptés
ci-dessus, plus 5 sans score de sévérité. Les chiffres changent à chaque mise à
jour des bases. Trois des neuf composants (`freertos`, `lwip`, `cjson`) n'ont
pas de CPE dans ce SBOM : leurs 32 résultats viennent donc de la recherche par
mot clé. Pour 21 d'entre eux, NVD n'a pas encore analysé quels produits et
versions sont concernés ; ils sont donc marqués comme non confirmés. Une
vérification manuelle de ces 21 résultats en novembre 2026 a montré que 6
s'appliquaient, que 12 concernaient d'autres produits ou d'autres versions, et
que 3 ne pouvaient pas être tranchés à partir de la description.

## Utilisation

### `scan` : analyser un SBOM (vulnérabilités et licences)

```bash
# Basic scan (table output, severity >= medium)
shieldbom scan product.spdx.json

# JSON output for CI pipelines
shieldbom scan product.spdx.json --format json

# SARIF output for GitHub Code Scanning / IDE integration
shieldbom scan product.cdx.xml --format sarif > results.sarif

# Only fail on critical/high severity
shieldbom scan product.cdx.json --severity high

# Also query NVD for every component
shieldbom scan product.cdx.json --nvd

# Write an SVG badge after the scan
shieldbom scan product.cdx.json --badge shieldbom-badge.svg
```

`--severity` accepte `critical`, `high`, `medium` (par défaut), `low` et `none`.

### `validate` : vérifier le format et la complétude d'un SBOM

```bash
shieldbom validate vendor-sbom.cdx.json
```

### `db` : gérer la base locale de vulnérabilités

```bash
# Download or update the local database
shieldbom db update

# Show database status
shieldbom db info

# Copy the database to a file for an air-gapped host, and load it there
shieldbom db export vuln-snapshot.db
shieldbom db import vuln-snapshot.db
```

### `init` : générer une configuration de CI

```bash
shieldbom init --ci github
```

`init` écrit `.github/workflows/shieldbom.yml` (`--ci github`, la valeur par
défaut) ou `gitlab-shieldbom.yml` (`--ci gitlab`), et toujours `shieldbom.toml`.
`--ci none` n'écrit que `shieldbom.toml`. Les fichiers existants sont conservés,
sauf avec `--force`. La CLI actuelle ne lit pas `shieldbom.toml`.

### Codes de sortie

| Code | Signification                                                                                                                                  |
| ---- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| 0    | Aucun problème au-dessus du seuil de sévérité                                                                                                  |
| 1    | Vulnérabilités ou conflits de licences détectés                                                                                                |
| 2    | Erreur d'entrée (SBOM mal formé, fichier manquant) ou analyse incomplète (au moins une requête de vulnérabilités a échoué) ; prioritaire sur 1 |

### Formats de sortie

- **Tableau** (par défaut) : un résumé lisible dans le terminal, avec le nombre
  de résultats par sévérité et les composants concernés.
- **JSON** (`--format json`) : un rapport structuré pour les outils en aval et
  les tableaux de bord.
- **SARIF** (`--format sarif`) : SARIF 2.1.0 pour GitHub Code Scanning, VS Code
  et les autres outils SARIF.
- **HTML** (`--format html`) : un rapport autonome à partager.
- **CRA** (`--format cra`) : un rapport HTML rapporté à l'annexe I du CRA de
  l'UE (voir plus bas).

### Où chaque composant est recherché

- **PURL pour laquelle [OSV.dev](https://osv.dev/) a des données** : OSV.dev.
  Cela couvre les écosystèmes de langages (`pkg:cargo`, `pkg:npm`, `pkg:pypi`,
  `pkg:maven`, `pkg:golang`, `pkg:nuget`, `pkg:gem`, `pkg:composer`, `pkg:hex`,
  `pkg:pub`, `pkg:cran`, `pkg:swift`, `pkg:hackage`, `pkg:bitnami`) et les
  distributions `pkg:deb/debian`, `pkg:deb/ubuntu`, `pkg:rpm/redhat`,
  `pkg:rpm/rocky-linux` et `pkg:rpm/suse`. OSV.dev indexe Debian et Ubuntu par
  paquet *source* (`openssl`, `zlib`), pas par paquet binaire (`libssl3`,
  `zlib1g`). Quand une PURL `pkg:deb` a un qualificatif `upstream` (comme en
  produit Syft), OSV.dev est interrogé pour ce paquet source. Sans lui, le
  paquet source est inconnu : le composant est alors aussi recherché dans NVD,
  et des résultats pour des paquets binaires peuvent encore manquer. Quand un
  tel composant n'a aucun résultat, il est signalé comme non vérifié et le
  rapport CRA n'attribue pas `PASS` au point sur les vulnérabilités (le code de
  sortie n'est pas affecté). Le qualificatif `distro` n'est pas envoyé à
  OSV.dev : les résultats couvrent donc toutes les versions de la distribution,
  et certains peuvent déjà être corrigés dans la version livrée.
- **Tout le reste** : [NVD](https://nvd.nist.gov/), par CPE quand le SBOM en
  contient une, sinon par mot clé. Cela inclut les PURL `pkg:deb` sans
  qualificatif `upstream` (en plus d'OSV.dev), les composants sans PURL,
  `pkg:generic` (courant dans les SBOM embarqués), `pkg:github`, `pkg:conan`,
  `pkg:apk` et d'autres distributions comme OpenWrt, Raspbian, CentOS ou Fedora.
  Les correspondances par mot clé sont imprécises : elles peuvent contenir des
  faux positifs et manquer des vulnérabilités. Une correspondance par mot clé
  est marquée comme non confirmée quand NVD n'a pas de données de produit ou de
  version pour la CVE, ou quand NVD ne la rattache qu'à un produit au nom voisin
  (par exemple `openssl.js` ou `openssl-feedstock`). Les résultats non confirmés
  comptent quand même pour le code de sortie. Ajouter des CPE au SBOM améliore
  les résultats.
- `--nvd` interroge NVD pour chaque composant, en plus d'OSV.dev.

NVD limite le débit des requêtes : environ 6,5 secondes par composant sans clé
d'API. Définir `SHIELDBOM_NVD_API_KEY`
([demander une clé](https://nvd.nist.gov/developers/request-an-api-key)) rend
les requêtes NVD environ dix fois plus rapides.

### Analyses en ligne et hors ligne

**Lors d'une analyse en ligne, une requête échouée n'est jamais signalée comme
« aucune vulnérabilité ».** Si une requête échoue (erreur réseau, limite de
débit, erreur d'API, résultat trop volumineux pour être lu en entier) ou si un
composant ne peut pas être interrogé, l'analyse est marquée `SCAN INCOMPLETE`
dans tous les formats de sortie. Les composants concernés sont listés (les 50
premiers dans les rapports, les 10 premiers sur stderr, avec le nombre des
autres), le code de sortie vaut 2, et le rapport CRA n'attribue pas `PASS` au
point sur les vulnérabilités. En SARIF, cela apparaît sous la forme
`invocations[].executionSuccessful: false`, avec une notification pour chaque
requête échouée listée.

Cela ne s'applique pas à `--offline`. Une analyse hors ligne ne connaît que le
contenu de l'instantané local, ne consulte pas le catalogue CISA KEV et ne
signale pas les composants pour lesquels l'instantané n'a pas de données. Les
rapports HTML et CRA hors ligne et le badge l'indiquent au lieu d'afficher un
résultat propre. Un résultat hors ligne propre signifie « rien trouvé dans
l'instantané », pas « analyse complète ».

`shieldbom db update` remplit `~/.shieldbom/vuln.db` depuis OSV.dev avec une
liste fixe de paquets de départ et de requêtes par écosystème. Ce n'est pas une
copie complète d'OSV.dev ni de NVD. Une analyse hors ligne refuse une base âgée
de 30 jours ou plus, sauf avec `--allow-stale`.

```bash
shieldbom db update
shieldbom scan --offline product.spdx.json
```

### Rapport sur le Cyber Resilience Act de l'UE

Le
[EU Cyber Resilience Act (Regulation 2024/2847)](https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng)
est entré en vigueur le 10 décembre 2024. L'obligation de l'article 14 de
signaler les vulnérabilités activement exploitées et les incidents graves
s'applique à partir du **11 septembre 2026**. Les principales obligations des
fabricants s'appliquent à partir du **11 décembre 2027**.

Le règlement impose aux fabricants d'identifier et de documenter les
vulnérabilités et les composants des produits comportant des éléments
numériques, notamment en établissant un SBOM (annexe I, partie II). ShieldBOM
aide pour une partie de ce travail : l'identification des vulnérabilités à
partir du SBOM et la documentation des composants. La conformité complète au CRA
comporte plus d'obligations qu'un seul outil ne peut en traiter.

`--format cra` produit un rapport HTML qui rapporte l'analyse du SBOM aux
références de l'annexe I du CRA, avec une liste de contrôle et les éléments qui
justifient chaque statut :

```bash
shieldbom scan sbom.spdx.json --format cra \
  --product-name "Smart Gateway" \
  --product-version "2.4.1" \
  --manufacturer "Acme Industrial GmbH" \
  --support-period "5 years from 2026-01-01" \
  --update-mechanism "Signed OTA updates over HTTPS" \
  > cra-report.html
```

Les options CRA sont facultatives. S'il manque `--product-name`,
`--product-version` ou `--manufacturer`, la CLI émet un avertissement et le
rapport porte le bandeau **DRAFT — NOT FOR COMPLIANCE USE**. Un rapport sans
identification du produit ne peut pas servir de documentation technique au sens
de l'annexe VII.

**Ce rapport est une donnée d'entrée pour le travail de conformité, pas une
évaluation de la conformité.** L'évaluation de la conformité est une procédure
juridique au titre de l'article 32 et de l'annexe VIII, menée par le fabricant
ou un organisme notifié, pas par un outil. Le rapport l'indique lui-même.

| Statut   | Signification                                                                |
| -------- | ---------------------------------------------------------------------------- |
| `PASS`   | Déterminable à partir du SBOM et satisfait                                   |
| `FAIL`   | Déterminable à partir du SBOM et non satisfait                               |
| `REVIEW` | Des résultats existent que cet outil ne peut pas trancher ; décision humaine |
| `N/A`    | Non déterminable à partir d'un SBOM ; requiert une attestation du fabricant  |

- **La sévérité n'est pas l'exploitabilité.** L'annexe I, partie I, point 2,
  lettre a, concerne les vulnérabilités *exploitables connues*. Lors d'une
  analyse en ligne, `PASS` n'est attribué que si aucune vulnérabilité connue n'a
  été trouvée et que toutes les requêtes ont réussi. Une entrée du
  [catalogue CISA KEV](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
  donne `FAIL` ; les autres résultats, et toute analyse incomplète, donnent
  `REVIEW`. Avec `--offline`, ce point vaut toujours `REVIEW`.
- **Lancer une analyse n'est pas un processus.** « Processus de traitement des
  vulnérabilités en place » vaut toujours `N/A`. L'annexe I, partie II exige une
  correction sans délai et des tests réguliers, ce qu'aucune analyse isolée ne
  démontre.

### Vérifier son propre analyseur

Une analyse qui annonce « 0 vulnérabilité » n'a peut-être rien pu rechercher.
Les SBOM de
[`crates/shieldbom-cli/tests/fixtures/known-answer/`](crates/shieldbom-cli/tests/fixtures/known-answer/)
contiennent des composants aux vulnérabilités connues, par exemple
`pkg:generic/openssl@3.0.8`, concerné par CVE-2023-2650. Les passer dans chaque
analyseur utilisé. Si une CVE connue n'apparaît pas et qu'aucun avertissement
n'est émis, l'analyseur ne voit pas ce type de composant.

### Limites

- Pas de génération de SBOM à partir de binaires ou de micrologiciels.
- Les versions sont comparées selon semver, avec prise en charge des suffixes
  alphabétiques à la manière d'OpenSSL (`1.0.1g`). Les versions en quatre
  parties (`1.2.3.4`) et les versions datées ne sont pas comparées correctement.
- Les règles de conflit de licences forment un ensemble intégré ; les politiques
  personnalisées ne sont pas prises en charge.
- Les métadonnées du rapport CRA sont passées à chaque appel ; il n'existe pas
  de profil de produit enregistré.
- `scan --db <path>` est accepté mais pas encore utilisé : les analyses
  utilisent toujours `~/.shieldbom/vuln.db`.
- Une analyse hors ligne sans base locale s'arrête sur une erreur avec le code
  de sortie 1, le même que pour des résultats. `shieldbom db info` indique si la
  base existe.

## Langues de l'interface graphique prises en charge

ShieldBOM n'a pas d'interface graphique : c'est un outil en ligne de commande et
une API HTTP, tous deux en anglais, et les rapports HTML et CRA sont produits en
anglais. Cette section est volontairement vide.

## Configuration

| Paramètre               | Type                     | Valeur par défaut           | Rôle                                             |
| ----------------------- | ------------------------ | --------------------------- | ------------------------------------------------ |
| `SHIELDBOM_NVD_API_KEY` | variable d'environnement | non définie                 | Clé d'API NVD ; relève la limite de débit de NVD |
| `SHIELDBOM_API_KEY`     | variable d'environnement | non définie                 | Clé d'API pour `scan --sync` (ou `--api-key`)    |
| `SHIELDBOM_SERVER_URL`  | variable d'environnement | `https://api.shieldbom.com` | Serveur pour `scan --sync` (ou `--server`)       |
| `~/.shieldbom/vuln.db`  | fichier                  | créé par `db update`        | Base locale de vulnérabilités pour `--offline`   |

Pour tous les paramètres et toutes les options, voir
[REFERENCE.md](REFERENCE.md) et le
[guide d'administration](documentation/Administrator_Guide.md).

## Sécurité

- Une analyse en ligne envoie les identifiants des composants (PURL, CPE, ou nom
  et version) à `api.osv.dev` et `services.nvd.nist.gov`, et télécharge le
  catalogue CISA KEV depuis `www.cisa.gov`. Utiliser `--offline` quand le
  contenu du SBOM ne doit pas quitter la machine.
- `scan --sync` envoie les résultats de l'analyse au serveur indiqué par
  `--server` (`https://api.shieldbom.com` par défaut). Sans `--sync`, rien n'est
  envoyé.
- Les binaires utilisent l'allocateur mimalloc en mode sécurisé. La CI et le
  workflow de publication vérifient PIE, Full RELRO et NX sur les binaires Linux
  avec [`scripts/verify_elf_hardening.sh`](scripts/verify_elf_hardening.sh).
- Les avis de sécurité au format CSAF 2.1 se trouvent dans [`csaf/`](csaf/).
- Pour signaler une vulnérabilité, voir [SECURITY.md](SECURITY.md).

## Compatibilité

Le workflow de publication produit ces cibles :

| Système | Architecture  | Triplet de cible             |
| ------- | ------------- | ---------------------------- |
| Linux   | x86_64        | `x86_64-unknown-linux-gnu`   |
| Linux   | arm64         | `aarch64-unknown-linux-musl` |
| macOS   | Apple Silicon | `aarch64-apple-darwin`       |
| Windows | x86_64        | `x86_64-pc-windows-msvc`     |

La CI n'exécute la suite de tests que sur `ubuntu-latest`. Les autres cibles se
compilent depuis les sources partout où Rust et un compilateur C sont
disponibles, mais elles ne sont pas testées.

## Documentation

- [QUICKSTART.md](QUICKSTART.md) : la première analyse, pas à pas.
- [Guide utilisateur](documentation/User_Guide.md) : analyses, rapports et usage
  en CI.
- [Guide d'administration](documentation/Administrator_Guide.md) : installation,
  base de données, serveur et exploitation.
- [Guide de dépannage](documentation/Troubleshooting_Guide.md) : pannes
  courantes et leurs causes.
- [Guide du développeur](documentation/Developer_Guide.md) : architecture, tests
  et outils.
- [Architecture (arc42)](documentation/arc42/en/) : la documentation
  d'architecture.
- [REFERENCE.md](REFERENCE.md) : commandes, options, points d'accès de l'API et
  codes de sortie.
- [structure.md](structure.md) : l'organisation du dépôt.
- [CHANGELOG.md](CHANGELOG.md) : les changements par version.

## Développement

```bash
cargo build --workspace
cargo test --workspace --all-targets
cargo fmt --check
cargo clippy -- -D warnings
```

Ce sont les commandes exécutées par la CI.

L'espace de travail contient trois crates : `crates/shieldbom-core` (analyseurs,
recherche, rapports), `crates/shieldbom-cli` (le binaire `shieldbom`) et
`crates/shieldbom-server` (une API HTTP). Outre les tests unitaires et
d'intégration, le dépôt contient des tests de propriétés, des cibles de fuzzing,
des preuves Kani, des exécutions Miri, des tests de mutation, des bancs d'essai,
une suite d'API Bruno (`test/bruno`) et une suite de rapports Playwright
(`test/playwright`). Le [guide du développeur](documentation/Developer_Guide.md)
explique comment les exécuter.

## Contribuer

Les contributions sont bienvenues. Lire [CONTRIBUTING.md](CONTRIBUTING.md) avant
d'ouvrir une *pull request*. [AUTHORS.md](AUTHORS.md) nomme les auteurs et
[MAINTAINERS.md](MAINTAINERS.md) les mainteneurs actuels. En cas de doute sur
l'adéquation d'un changement au projet, ouvrir d'abord un ticket.

### Feuille de route

Le travail porte aujourd'hui sur la précision des requêtes : moins de faux
positifs et d'oublis, et rendre visible le cas où une requête était impossible.
Idées **non planifiées**, reprises seulement à la demande des utilisateurs :
intégration à Yocto et Buildroot, génération de SBOM à partir de binaires,
intégrations CI/CD et tableau de bord web. Si l'une d'elles compte, ouvrir un
ticket.

## Licence

Sous licence Apache License, Version 2.0 (`Apache-2.0`). Voir
[LICENSE](LICENSE).

Sauf mention contraire explicite, toute contribution soumise intentionnellement
pour inclusion dans ce projet, au sens de la licence Apache-2.0, est placée sous
les mêmes conditions, sans conditions supplémentaires.
