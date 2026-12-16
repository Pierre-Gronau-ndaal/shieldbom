# Guide de l'utilisateur de ShieldBOM

[English](User_Guide.md) | [Deutsch](User_Guide.de.md) | Français |
[Español](User_Guide.es.md) | [Italiano](User_Guide.it.md)

Ce guide montre comment analyser une SBOM avec la commande `shieldbom` et
comment lire les résultats. Il montre aussi comment arrêter un pipeline CI avec
le code de sortie et comment envoyer des analyses à un `shieldbom-server`. Le
guide s'applique à ShieldBOM 0.3.5.

Chaque option, valeur par défaut et champ d'API figure dans la
[référence](../REFERENCE.md). Pour installer et exploiter le serveur, voir le
[guide de l'administrateur](Administrator_Guide.fr.md). Pour trouver la cause
d'une défaillance, voir le [guide de dépannage](Troubleshooting_Guide.fr.md).

## Ce que ShieldBOM vérifie

ShieldBOM lit une nomenclature logicielle (SBOM) et effectue deux vérifications
sur chaque composant :

- **Vulnérabilités.** ShieldBOM compare le nom, la version, l'URL de paquet
  (PURL) et le CPE du composant aux données publiques de vulnérabilités.
- **Licences.** ShieldBOM détecte les licences copyleft, les licences manquantes
  et les identifiants de licence qu'il ne connaît pas.

ShieldBOM ne modifie pas le fichier SBOM. Les résultats vont sur la sortie
standard. Les messages de progression, les avertissements et les notes vont sur
la sortie d'erreur standard.

### Formats SBOM pris en charge

| Format    | Versions         | Extensions de fichier détectées |
| --------- | ---------------- | ------------------------------- |
| SPDX      | 2.3 (JSON)       | `.spdx.json`                    |
| SPDX      | 2.3 (tag-value)  | `.spdx`, `.spdx.tv`             |
| CycloneDX | 1.4 à 1.7 (JSON) | `.cdx.json`, `.bom.json`        |
| CycloneDX | 1.4 à 1.7 (XML)  | `.cdx.xml`, `.bom.xml`          |

Si le nom du fichier a une autre extension, ShieldBOM examine le contenu. Un
fichier JSON avec `spdxVersion` est du SPDX. Un fichier JSON avec `bomFormat`
est du CycloneDX. Un fichier qui commence par `SPDXVersion:` est du SPDX
tag-value. Un fichier XML qui contient `cyclonedx` est du CycloneDX XML.

ShieldBOM accepte des fichiers de 50 MiB au plus et de 100 000 composants au
plus. Les champs CycloneDX que ShieldBOM lit figurent dans le
[README](../README.md).

### Sources de vulnérabilités

| Source   | Quand ShieldBOM l'utilise                                                           |
| -------- | ----------------------------------------------------------------------------------- |
| OSV.dev  | Pour chaque composant dont le type de PURL est couvert par OSV.dev                  |
| NVD      | Pour les composants sans une telle PURL, et pour tous avec `--nvd`                  |
| CISA KEV | Pour chaque analyse en ligne, afin de marquer les vulnérabilités exploitées connues |

Une analyse en ligne nécessite une connexion réseau vers ces services. Une
analyse hors ligne utilise uniquement une copie locale des données de
vulnérabilités. L'analyse hors ligne n'utilise pas le catalogue CISA KEV.

## Prérequis

- Une commande `shieldbom` installée. Le [README](../README.md) décrit la
  procédure d'installation.
- Un fichier SBOM dans l'un des formats pris en charge.
- Pour une analyse en ligne : une connexion réseau vers OSV.dev, la NVD et le
  catalogue CISA KEV.

## Vérifier la version installée

1. Afficher la version :

   ```bash
   shieldbom version
   ```

   La sortie ressemble à :

   ```text
   shieldbom 0.3.5
   ```

## Valider un fichier SBOM

Valider un fichier avant de l'analyser. La validation lit le fichier et compte
les composants. Elle ne recherche pas de vulnérabilités.

1. Valider le fichier d'exemple SPDX :

   ```bash
   shieldbom validate examples/smart-gateway-firmware.spdx.json
   ```

   La sortie est :

   ```text
   Valid SPDX 2.3 (JSON) with 9 components
   ```

2. Si la sortie commence par `Validation failed:`, le format n'est pas pris en
   charge ou le fichier n'est pas correct. Corriger le fichier SBOM. Puis
   refaire l'étape 1.

Le code de sortie est 0 pour un fichier valide et 2 pour un fichier non valide.

## Analyser les fichiers SBOM d'exemple

Le répertoire `examples/` contient un produit micrologiciel dans deux formats.
Le [README des exemples](../examples/README.md) décrit les composants.

1. Analyser l'exemple SPDX :

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json
   ```

2. Analyser l'exemple CycloneDX :

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json
   ```

3. Lire le tableau de la sortie. La section « Lire les résultats de l'analyse »
   de ce guide explique le tableau.

Les exemples contiennent un composant BusyBox sous la licence `GPL-2.0-only`.
Ainsi, chaque analyse des exemples affiche un problème de licence. Une analyse
complète des exemples donne le code de sortie 1.

## Analyser son propre fichier SBOM

1. Analyser le fichier :

   ```bash
   shieldbom scan your-product.spdx.json
   ```

2. Lire les lignes de la sortie d'erreur standard. La première ligne indique le
   nombre de composants et le format détecté :

   ```text
   Parsed 9 components from "your-product.spdx.json" (SPDX 2.3 (JSON))
   ```

3. Lire les résultats sur la sortie standard.

4. Vérifier le code de sortie :

   ```bash
   echo $?
   ```

Pour interroger la NVD pour tous les composants, ajouter `--nvd`. La NVD limite
le débit des requêtes. Ainsi, une analyse avec `--nvd` est plus lente. Pour
obtenir une limite plus élevée, définir une clé d'API NVD dans la variable
d'environnement `SHIELDBOM_NVD_API_KEY` avant l'analyse.

## Choisir un format de sortie

Utiliser `--format` (forme courte `-f`) pour choisir le format des résultats. Le
format par défaut est `table`.

| Format  | Contenu                                     | Usage                        |
| ------- | ------------------------------------------- | ---------------------------- |
| `table` | Tableau texte pour un terminal              | Revue manuelle               |
| `json`  | Le rapport d'analyse complet en JSON        | Scripts, envoi au serveur    |
| `sarif` | SARIF 2.1.0                                 | Outils d'analyse de code     |
| `html`  | Rapport HTML                                | Revue dans un navigateur web |
| `cra`   | Rapport HTML pour l'EU Cyber Resilience Act | Documentation technique      |

Tous les formats écrivent sur la sortie standard. Pour conserver un rapport,
rediriger la sortie standard vers un fichier.

1. Écrire un rapport JSON :

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format json > report.json
   ```

2. Écrire un rapport HTML :

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format html > report.html
   ```

3. Ouvrir `report.html` dans un navigateur web.

### Créer un rapport CRA

Le format `cra` nécessite l'identification du produit et du fabricant.

1. Écrire le rapport CRA avec les données du produit :

   ```bash
   shieldbom scan sbom.spdx.json --format cra --product-name "Smart Gateway" --product-version "2.4.1" --manufacturer "Example Manufacturer" --support-period "5 years from 2026-01-01" --update-mechanism "Signed OTA over HTTPS" > cra-report.html
   ```

2. Lire la sortie d'erreur standard. Si une valeur manque, ShieldBOM affiche cet
   avertissement :

   ```text
   Warning: incomplete product identification (--product-name, --product-version, --manufacturer missing). The CRA report will contain placeholders and is marked as not suitable for compliance use.
   ```

3. Si l'avertissement s'affiche, ajouter les options manquantes. Puis refaire
   l'étape 1.

> **AVIS :** Le rapport CRA ne certifie pas la conformité à l'EU Cyber
> Resilience Act. Les décisions de conformité relèvent de la responsabilité de
> l'utilisateur.

### Écrire un badge d'état

1. Ajouter `--badge` et un chemin pour le fichier SVG :

   ```bash
   shieldbom scan sbom.cdx.json --badge shieldbom-badge.svg
   ```

2. Copier l'extrait de README que ShieldBOM écrit sur la sortie d'erreur
   standard.

## Lire les résultats de l'analyse

Le format `table` comprend ces parties :

- Un en-tête avec le fichier, le format détecté et le nombre de composants.
- Une ligne de synthèse avec le nombre de constats critiques, élevés, moyens et
  faibles.
- La section `Vulnerabilities`. Chaque ligne indique la gravité, l'identifiant
  de la vulnérabilité, le composant et la version. Les lignes suivantes donnent
  une courte description et, si elles existent, les données du tableau
  ci-dessous.
- La section `License Issues`. Chaque ligne indique le type de problème, le
  composant, la version et une description.
- La ligne `No issues found.` si l'analyse est complète et sans constat.

ShieldBOM écrit un avertissement de non-responsabilité sur la sortie d'erreur
standard après le tableau.

| Ligne sous un constat | Signification                                                                        |
| --------------------- | ------------------------------------------------------------------------------------ |
| `Fix: upgrade to`     | La première version qui corrige la vulnérabilité                                     |
| `CISA KEV`            | La vulnérabilité figure dans le catalogue CISA des vulnérabilités exploitées connues |
| `Unconfirmed:`        | Les données NVD ne confirment pas que cette version est concernée                    |

Exemple de problème de licence tiré des fichiers d'exemple :

```text
  [Copyleft] busybox @ 1.36.0 - Copyleft license 'GPL-2.0-only' detected - may conflict with proprietary distribution
```

### Niveaux de gravité

ShieldBOM utilise ces niveaux de gravité : `CRITICAL`, `HIGH`, `MEDIUM`, `LOW`,
`NONE` et `UNKNOWN`. Un constat a le niveau `UNKNOWN` si la source ne donne
aucune gravité. La ligne de synthèse ne compte pas les constats `UNKNOWN`.

### Avertissements et notes sur la sortie d'erreur standard

Lire la sortie d'erreur standard après chaque analyse. Ces messages indiquent
qu'un résultat n'est pas complet :

| Le message commence par        | Signification                                                               |
| ------------------------------ | --------------------------------------------------------------------------- |
| `Warning: SCAN INCOMPLETE`     | Une ou plusieurs recherches ont échoué. Le code de sortie est 2.            |
| `Note: ... Debian/Ubuntu`      | Certains paquets Debian ou Ubuntu n'ont pas de données de paquet source.    |
| `Note: offline scan.`          | Seules les données locales ont été utilisées. CISA KEV n'a pas été vérifié. |
| `Warning: No components found` | La SBOM ne contient aucun composant. Le code de sortie est 2.               |

Un résultat sans constat ne prouve pas qu'un composant n'a aucune vulnérabilité.

## Problèmes de licence

ShieldBOM signale trois types de problèmes de licence :

| Type en JSON       | Type dans le tableau | Cause                                             |
| ------------------ | -------------------- | ------------------------------------------------- |
| `CopyleftDetected` | `Copyleft`           | Une licence copyleft, par exemple `GPL-2.0-only`  |
| `MissingLicense`   | `Missing License`    | Le composant n'a pas de licence                   |
| `UnknownLicense`   | `Unknown License`    | ShieldBOM ne connaît pas l'identifiant de licence |

ShieldBOM ignore les identifiants `LicenseRef-`, `NOASSERTION` et `NONE`. Une
licence copyleft n'est pas une erreur. Elle peut entrer en conflit avec la
distribution d'un logiciel propriétaire. Examiner chaque constat copyleft avec
le service juridique.

Chaque problème de licence fixe le code de sortie à 1. L'option `--severity` ne
modifie pas ce comportement.

## Analyser sans connexion réseau

Une analyse hors ligne utilise une base de données locale de vulnérabilités dans
`~/.shieldbom/vuln.db`. La commande `db update` remplit cette base à partir
d'OSV.dev pour une liste fixe de paquets. Ainsi, une analyse hors ligne trouve
moins de vulnérabilités qu'une analyse en ligne.

### Préparer la base de données locale

Effectuer ces étapes sur un ordinateur doté d'une connexion réseau.

1. Télécharger les données de vulnérabilités :

   ```bash
   shieldbom db update
   ```

2. Afficher l'état de la base de données :

   ```bash
   shieldbom db info
   ```

3. Vérifier que la ligne `Last updated:` affiche la date du jour.

### Transférer la base de données vers un ordinateur sans connexion réseau

1. Sur l'ordinateur connecté, exporter la base de données :

   ```bash
   shieldbom db export vuln-db.sqlite
   ```

2. Copier `vuln-db.sqlite` sur l'ordinateur sans connexion réseau.

3. Sur cet ordinateur, importer le fichier :

   > **AVIS :** L'importation remplace la base de données locale dans
   > `~/.shieldbom/vuln.db`. Exporter d'abord la base actuelle s'il faut la
   > conserver.

   ```bash
   shieldbom db import vuln-db.sqlite
   ```

4. Vérifier que la sortie affiche `Database imported successfully.`

### Lancer une analyse hors ligne

1. Analyser le fichier en mode hors ligne :

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json --offline
   ```

2. Lire les avertissements sur l'âge de la base de données :

   | Âge de la base de données | Résultat                                                 |
   | ------------------------- | -------------------------------------------------------- |
   | Moins de 7 jours          | Aucun message                                            |
   | 7 à 29 jours              | Un avertissement. L'analyse continue.                    |
   | 30 jours ou plus          | Une erreur. L'analyse s'arrête avec le code de sortie 2. |

3. Si la base de données a 30 jours ou plus, la mettre à jour. Si la mise à jour
   est impossible, ajouter `--allow-stale` à la commande.

Si la base de données locale n'existe pas, l'analyse hors ligne s'arrête avec ce
message :

```text
Error: Database error: Local vulnerability database not found at /home/user/.shieldbom/vuln.db. Run 'shieldbom db update' first.
```

## Utiliser le code de sortie dans un pipeline CI

La commande `scan` renvoie l'un de ces codes de sortie :

| Code de sortie | Signification                                                                    |
| -------------- | -------------------------------------------------------------------------------- |
| 0              | L'analyse est complète. Aucun constat n'atteint ni ne dépasse le seuil.          |
| 1              | Une vulnérabilité atteint ou dépasse le seuil, ou un problème de licence existe. |
| 2              | L'entrée n'est pas valide, ou l'analyse n'est pas complète.                      |

Le code de sortie 2 a priorité sur le code de sortie 1. Une analyse incomplète
donne le code de sortie 2, même si elle a trouvé des vulnérabilités.

D'autres erreurs donnent aussi le code de sortie 1. Par exemple, une base de
données locale absente en mode hors ligne et un envoi échoué avec `--sync`. La
cause figure sur la sortie d'erreur standard.

### Définir le seuil de gravité

L'option `--severity` définit le seuil pour le code de sortie. Les valeurs sont
`critical`, `high`, `medium`, `low` et `none`. La valeur par défaut est
`medium`.

Le seuil ne filtre pas le rapport. Le rapport affiche toujours tous les
constats. Un constat de niveau `UNKNOWN` atteint ou dépasse toujours le seuil.

1. Arrêter le pipeline uniquement pour les constats élevés et critiques :

   ```bash
   shieldbom scan sbom.cdx.json --severity high
   ```

### Ajouter ShieldBOM à un pipeline CI

La commande `init` écrit une configuration CI et un fichier `shieldbom.toml`
dans le répertoire courant.

1. Aller dans le répertoire racine du projet.

2. Créer le workflow GitHub Actions :

   ```bash
   shieldbom init --ci github
   ```

   La commande écrit `.github/workflows/shieldbom.yml` et `shieldbom.toml`.

3. Pour GitLab CI, utiliser `--ci gitlab` à la place. La commande écrit
   `gitlab-shieldbom.yml`. Copier le job de ce fichier dans `.gitlab-ci.yml`.

4. Ouvrir le fichier de workflow. Remplacer `sbom.cdx.json` par le chemin de la
   SBOM du projet.

5. Valider (commit) les fichiers et les pousser (push).

Si un fichier existe, `init` s'arrête avec une erreur. Pour remplacer le
fichier, ajouter `--force`.

> **AVIS :** Dans ShieldBOM 0.3.5, la commande `scan` ne lit pas
> `shieldbom.toml`. Indiquer les options sur la ligne de commande.

## Utiliser l'API du serveur

Un `shieldbom-server` conserve les résultats d'analyse de chaque compte. Le
serveur écoute sur le port 3000 et utilise HTTP en clair. Dans les exemples,
l'URL du serveur est `http://localhost:3000`. Utiliser l'URL fournie par
l'administrateur.

Tous les corps de requête et de réponse sont en JSON. Une réponse d'erreur a un
seul champ, `error`, par exemple `{"error":"invalid email"}`.

### Obtenir une clé d'API

1. Enregistrer un compte avec son adresse e-mail :

   ```bash
   curl -s -X POST http://localhost:3000/api/v1/auth/register -H 'Content-Type: application/json' -d '{"email":"user@example.com"}'
   ```

2. Lire la réponse. La réponse ressemble à :

   ```json
   {"account_id":"acc_a05d7e0f-a029-40c0-b416-f177fb735a83","email":"user@example.com","api_key":"sk_live_...","key_prefix":"sk_live_98273a9","plan":"free"}
   ```

3. Conserver la valeur de `api_key` dans un coffre à secrets.

   > **AVIS :** Le serveur n'affiche la clé d'API qu'une seule fois. Le serveur
   > ne conserve qu'un hachage de la clé. Une clé perdue ne peut pas être
   > récupérée.

4. Définir la clé dans l'environnement du shell :

   ```bash
   export SHIELDBOM_API_KEY='sk_live_...'
   ```

Chaque adresse e-mail ne peut être enregistrée qu'une seule fois. Un second
enregistrement renvoie HTTP 400 avec `email already registered`.

### Envoyer une analyse avec la commande shieldbom

1. Définir l'URL du serveur :

   ```bash
   export SHIELDBOM_SERVER_URL=http://localhost:3000
   ```

2. Analyser le fichier et envoyer le résultat :

   ```bash
   shieldbom scan examples/smart-gateway-firmware.spdx.json --sync
   ```

3. Vérifier que la sortie d'erreur standard affiche une ligne semblable à :

   ```text
   Scan uploaded successfully (id: a7df5326-a05e-4ef7-9e93-b4be9263497e, components: 9, vulns: 24)
   ```

> **AVIS :** Sans `SHIELDBOM_SERVER_URL` ni `--server`, `--sync` envoie le
> résultat à `https://api.shieldbom.com`.

### Envoyer une analyse avec curl

1. Écrire le résultat de l'analyse en JSON :

   ```bash
   shieldbom scan examples/smart-gateway-firmware.cdx.json --format json > report.json
   ```

2. Envoyer le fichier au serveur :

   ```bash
   curl -s -X POST http://localhost:3000/api/v1/scans -H "Authorization: Bearer $SHIELDBOM_API_KEY" -H 'Content-Type: application/json' --data-binary @report.json
   ```

3. Lire la réponse. Le champ `id` identifie l'analyse sur le serveur.

### Lister ses analyses

Le serveur n'affiche que les analyses du compte. L'analyse la plus récente
apparaît en premier.

1. Obtenir la première page d'analyses :

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" 'http://localhost:3000/api/v1/scans'
   ```

2. Obtenir la page suivante. Fixer `offset` au nombre d'analyses déjà obtenues :

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" 'http://localhost:3000/api/v1/scans?limit=20&offset=20'
   ```

3. Refaire l'étape 2 avec un `offset` plus grand jusqu'à ce que la réponse soit
   `[]`.

| Paramètre | Défaut | Valeurs autorisées                                                             |
| --------- | ------ | ------------------------------------------------------------------------------ |
| `limit`   | 20     | 1 à 100. Une valeur plus petite devient 1. Une valeur plus grande devient 100. |
| `offset`  | 0      | 0 ou plus. Une valeur négative devient 0.                                      |

Chaque élément de la liste contient les compteurs de l'analyse :
`total_components`, `total_vulns`, `critical_count`, `high_count`,
`medium_count`, `low_count` et `license_issues`.

### Obtenir une analyse

1. Obtenir l'analyse avec son identifiant :

   ```bash
   curl -s -H "Authorization: Bearer $SHIELDBOM_API_KEY" http://localhost:3000/api/v1/scans/a7df5326-a05e-4ef7-9e93-b4be9263497e
   ```

2. Lire le champ `report`. Ce champ contient le rapport d'analyse complet.

Si l'analyse n'existe pas dans le compte, le serveur renvoie HTTP 404.

### Erreurs de l'API

| Statut HTTP | Valeur de `error`              | Cause                                               |
| ----------- | ------------------------------ | --------------------------------------------------- |
| 400         | `invalid email`                | L'adresse e-mail est vide ou ne contient pas de `@` |
| 400         | `email already registered`     | Un compte existe déjà pour cette adresse e-mail     |
| 401         | `missing Authorization header` | La requête n'a pas d'en-tête `Authorization`        |
| 401         | `invalid Authorization format` | L'en-tête ne commence pas par `Bearer`              |
| 401         | `invalid or revoked API key`   | Le serveur ne connaît pas la clé d'API              |
| 404         | `scan <id> not found`          | L'identifiant d'analyse n'existe pas dans le compte |

Si le corps de `POST /api/v1/scans` n'est pas un rapport JSON de ShieldBOM, le
serveur renvoie HTTP 422 avec un message en texte brut.

## Documents associés

- [Référence](../REFERENCE.md) : toutes les commandes, options, variables
  d'environnement et champs d'API.
- [README](../README.md) : installation et présentation du produit.
- [README des exemples](../examples/README.md) : les fichiers SBOM d'exemple.
- [Guide de l'administrateur](Administrator_Guide.fr.md) : installer et
  exploiter `shieldbom-server`.
- [Guide de dépannage](Troubleshooting_Guide.fr.md) : causes et corrections des
  défaillances.

## Références

Spécifications et services :

- [Spécification SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/)
- [Présentation de la spécification CycloneDX](https://cyclonedx.org/specification/overview/)
- [Schéma OSV](https://ossf.github.io/osv-schema/)
- [Documentation de l'API OSV.dev](https://google.github.io/osv.dev/api/)
- [API NVD Vulnerability 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Catalogue CISA Known Exploited Vulnerabilities](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695 : spécification de nommage CPE 2.3](https://csrc.nist.gov/pubs/ir/7695/final)
- [Spécification Package URL (PURL)](https://github.com/package-url/purl-spec)
- [Spécification OASIS SARIF 2.1.0](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html)
- [Règlement (UE) 2024/2847, le Cyber Resilience Act](https://eur-lex.europa.eu/eli/reg/2024/2847/oj)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Outils :

- [Manuel de curl](https://curl.se/docs/manpage.html)

Documents associés dans ce dépôt :

- [Référence de ShieldBOM : commandes, options et API HTTP](../REFERENCE.md)
- [Guide de l'administrateur](Administrator_Guide.fr.md)
- [Guide de dépannage](Troubleshooting_Guide.fr.md)
- [Guide du développeur](Developer_Guide.fr.md)
- [Documentation d'architecture arc42](arc42/en/)
