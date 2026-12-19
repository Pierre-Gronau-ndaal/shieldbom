# Guide de dépannage de bomscan

Ce guide aide à trouver et corriger les défaillances de bomscan 0.3.9 : l'outil
en ligne de commande `bomscan` et l'API HTTP `bomscan-server`. Chaque entrée
donne le symptôme (le message affiché), la cause et le remède. Les messages sont
copiés du code source.

Pour les défaillances de l'hôte (CPU, mémoire, disque, réseau, systemd, noyau),
voir les sections à la fin de ce guide.

## Utilisation de ce guide

1. Relever le code de sortie de la commande (voir
   [Codes de sortie](#codes-de-sortie)).
2. Relever le message sur la sortie d'erreur standard.
3. Chercher le début du message dans ce guide.
4. Exécuter les étapes du remède.
5. Exécuter de nouveau la commande et vérifier que le message n'apparaît plus.

## Codes de sortie

`bomscan scan` utilise ces codes de sortie :

| Code | Signification                                                                                                                        |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------ |
| 0    | L'analyse est complète. Aucune vulnérabilité au seuil `--severity` ou au-dessus, et aucun problème de licence.                       |
| 1    | L'analyse est complète et a trouvé des vulnérabilités au seuil ou au-dessus, ou des problèmes de licence. Voir aussi l'avis.         |
| 2    | L'entrée n'est pas valide, la base hors ligne est trop ancienne, ou l'analyse est incomplète (une ou plusieurs requêtes ont échoué). |

> **AVIS :** Le code de sortie 1 a deux sens. Selon `--help`, les erreurs
> donnent le code 2. Ce n'est vrai que pour les erreurs d'entrée, une base hors
> ligne périmée et les lacunes d'analyse. Les autres erreurs arrêtent le
> programme avec le code 1, le même code que « résultats au-dessus du seuil ».
> Exemples : `--sync` sans clé d'API, un envoi échoué et une base hors ligne
> absente. Dans un pipeline de CI, lire la sortie d'erreur standard avant de
> conclure que le code 1 signifie des résultats.

Ces erreurs donnent le code de sortie 1 et commencent par `Error:` :

- Les erreurs de `bomscan db update`, `db export` et `db import`.
- Une base hors ligne absente pendant `bomscan scan --offline`.
- Toutes les erreurs de `--sync`.
- Les erreurs de `bomscan init`.
- Une sortie standard fermée avant l'écriture du rapport, par exemple dans
  `bomscan scan ... | head` : `Error: Broken pipe (os error 32)`.

`bomscan validate` donne le code de sortie 2 et le message `Validation failed:`
si le fichier n'est pas un SBOM valide.

## Collecter les données de diagnostic

Exécuter ces étapes avant de signaler un problème.

1. Noter la version :

   ```bash
   bomscan version
   ```

2. Noter l'état de la base hors ligne :

   ```bash
   bomscan db info
   ```

3. Valider le fichier SBOM sans recherche de vulnérabilités :

   ```bash
   bomscan validate sbom.cdx.json
   ```

4. Exécuter de nouveau l'analyse avec les journaux de débogage. Le filtre des
   journaux est la variable d'environnement `RUST_LOG` :

   ```bash
   RUST_LOG=debug bomscan scan sbom.cdx.json
   ```

   Les lignes de journal vont sur la sortie standard, avec le rapport. Utiliser
   le format tableau par défaut pour collecter les journaux. Ne pas utiliser les
   journaux comme rapport JSON.

5. Noter le code de sortie :

   ```bash
   echo "$?"
   ```

## Défaillances du fichier d'entrée

`bomscan scan` et `bomscan validate` lisent le fichier SBOM avec le même
analyseur. Les erreurs de cette section donnent le code de sortie 2.

### Le fichier est illisible

**Symptôme :**
`Error: Failed to read metadata: <path>: No such file or directory` ou
`Error: Failed to read file: <path>: ...`.

**Cause :** Le chemin est incorrect, l'utilisateur ne peut pas lire le fichier,
ou le fichier n'est pas du texte UTF-8 valide.

**Remède :**

1. Vérifier que le chemin est correct.

2. Vérifier que l'utilisateur peut lire le fichier :

   ```bash
   ls -l sbom.cdx.json
   ```

3. Vérifier que le fichier est du texte UTF-8 :

   ```bash
   file sbom.cdx.json
   ```

### Le fichier dépasse 50 Mio

**Symptôme :** `Error: Input file too large: <n> bytes (max 50 MB)`.

**Cause :** bomscan ne lit pas les fichiers de plus de 50 Mio (52 428 800
octets). Cette limite protège le processus contre l'épuisement de la mémoire.

**Remède :**

1. Vérifier que le fichier est un SBOM et non une archive ou un journal.
2. Diviser le SBOM en SBOM plus petits, par exemple un SBOM par image ou par
   sous-projet.
3. Analyser chaque SBOM plus petit.

### Le SBOM contient plus de 100 000 composants

**Symptôme :** `Error: Too many components: <n> (max 100,000)`.

**Cause :** bomscan n'accepte pas de SBOM de plus de 100 000 composants.

**Remède :** Diviser le SBOM en SBOM plus petits. Analyser chaque SBOM plus
petit.

### bomscan ne détecte pas le format

**Symptôme :**
`Error: Unsupported SBOM format: Could not detect format for: <path>`.

**Cause :** bomscan détermine le format d'abord par le nom du fichier, puis par
le contenu :

| Le nom du fichier se termine par | Format         |
| -------------------------------- | -------------- |
| `.spdx.json`                     | SPDX JSON      |
| `.spdx`, `.spdx.tv`              | SPDX tag-value |
| `.cdx.json`, `.bom.json`         | CycloneDX JSON |
| `.cdx.xml`, `.bom.xml`           | CycloneDX XML  |

| Contenu                                                            | Format         |
| ------------------------------------------------------------------ | -------------- |
| Objet JSON avec la clé `spdxVersion`                               | SPDX JSON      |
| Objet JSON avec la clé `bomFormat`                                 | CycloneDX JSON |
| Texte qui commence par `SPDXVersion:`                              | SPDX tag-value |
| Texte qui commence par `<` et contient `cyclonedx` (en minuscules) | CycloneDX XML  |

Si aucune règle ne s'applique, le format est inconnu.

**Remède :**

1. Renommer le fichier avec l'une des extensions du premier tableau.
2. S'il est impossible de renommer le fichier, vérifier que le contenu
   correspond à l'une des règles du second tableau.
3. Vérifier que le fichier est en SPDX 2.3 ou CycloneDX 1.4 à 1.7. bomscan ne
   lit pas d'autres formats.

### L'analyseur rejette le contenu

**Symptôme :** L'un de ces messages :

- `Error: Failed to parse SBOM: SPDX JSON: <detail>`
- `Error: Failed to parse SBOM: CycloneDX JSON: <detail>`
- `Error: Failed to parse SBOM: CycloneDX XML: <detail>`

**Cause :** Le nom du fichier ou le contenu a choisi un analyseur, mais le
contenu n'est pas valide pour ce format. Une cause fréquente est une extension
incorrecte, par exemple du contenu XML dans un fichier nommé `sbom.cdx.json`.

**Remède :**

1. Lire `<detail>`. Il indique la ligne, la colonne ou le champ incorrect.
2. Vérifier que l'extension correspond au contenu.
3. Générer de nouveau le SBOM avec le générateur de SBOM.
4. Exécuter `bomscan validate <file>` pour vérifier que le fichier est correct.

### Le fichier XML contient une déclaration DOCTYPE ou ENTITY

**Symptôme :**

```text
Error: Failed to parse SBOM: XML DOCTYPE/ENTITY declarations are not allowed for security reasons
```

**Cause :** Le fichier CycloneDX XML contient le texte `<!DOCTYPE` ou `<!ENTITY`
(en majuscules ou en minuscules, à n'importe quelle position, même dans un
commentaire). bomscan rejette ces déclarations pour empêcher les attaques par
entité externe XML (XXE) et par expansion d'entités.

**Remède :**

1. Trouver la déclaration :

   ```bash
   grep -n -i -e '<!DOCTYPE' -e '<!ENTITY' sbom.cdx.xml
   ```

2. Vérifier que le fichier provient d'une source de confiance.

3. Générer de nouveau le SBOM sans déclaration de type de document, ou utiliser
   CycloneDX JSON.

> **AVIS :** Ne pas retirer la déclaration d'un SBOM qui n'est pas de confiance.
> Une déclaration d'entité inattendue peut être une attaque. Établir d'abord
> l'origine du fichier.

### Le SBOM ne contient aucun composant

**Symptôme :**
`Warning: No components found in SBOM file. The file may be malformed or empty.`
Le code de sortie est 2.

**Cause :** L'analyseur a lu le fichier sans erreur, mais n'a trouvé aucun
composant. Exemples : un fichier CycloneDX sans tableau `components`, ou un
fichier SPDX sans paquets. bomscan ne recherche pas de vulnérabilités pour un
SBOM vide.

**Remède :**

1. Vérifier que le générateur de SBOM a trouvé les dépendances du projet.
2. Vérifier que les composants sont dans le tableau `components` de premier
   niveau (CycloneDX) ou dans `packages` (SPDX).
3. Générer de nouveau le SBOM.

## Défaillances de la recherche de vulnérabilités

Une analyse en ligne envoie des requêtes à ces services :

| Service  | Utilisé pour                                                                                                  |
| -------- | ------------------------------------------------------------------------------------------------------------- |
| OSV.dev  | Les composants avec une URL de paquet (PURL) d'un type que couvre OSV.dev                                     |
| NVD      | Les composants sans PURL, avec un type de PURL que OSV.dev ne couvre pas, ou tous les composants avec `--nvd` |
| CISA KEV | Le catalogue des vulnérabilités exploitées connues, pour les résultats                                        |

Une requête échouée n'arrête pas l'analyse. bomscan l'enregistre comme lacune
d'analyse.

### L'analyse est incomplète (code de sortie 2)

**Symptôme :**

```text
Warning: SCAN INCOMPLETE - <n> vulnerability lookup(s) failed or were not possible. The result is NOT evidence of absence of vulnerabilities (exit code 2).
  - <component> @ <version> [<source>]: <reason>
```

bomscan affiche les 10 premières lacunes, puis `... and <n> more`.

**Cause :** Une ou plusieurs requêtes n'ont pas donné de résultat. Le rapport
est incomplet. bomscan donne le code de sortie 2 même en présence de résultats,
car le résultat n'est pas fiable.

**Remède :** Trouver la `<reason>` dans ce tableau et appliquer le remède
correspondant.

| Raison                                                                 | Remède                                                                                         |
| ---------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| `no version in SBOM; not queried`                                      | Ajouter la version du composant dans le SBOM.                                                  |
| `not queried: OSV.dev unreachable or not responding`                   | Voir [OSV.dev ou NVD est injoignable](#osvdev-ou-nvd-est-injoignable).                         |
| `not queried: NVD unreachable or not responding`                       | Voir [OSV.dev ou NVD est injoignable](#osvdev-ou-nvd-est-injoignable).                         |
| `request timed out`, `could not connect`, `request failed`             | Voir [OSV.dev ou NVD est injoignable](#osvdev-ou-nvd-est-injoignable).                         |
| `unreadable response`                                                  | Relancer l'analyse plus tard. Le service a envoyé une réponse que bomscan ne peut pas lire.    |
| `HTTP <code>` (other status)                                           | Relancer l'analyse plus tard. Le service a envoyé un statut d'erreur.                          |
| `rate limited (HTTP 429); set BOMSCAN_NVD_API_KEY or retry later`      | Voir [NVD est lent ou limite le débit](#nvd-est-lent-ou-limite-le-d%C3%A9bit).                 |
| `HTTP 403; check BOMSCAN_NVD_API_KEY or retry later`                   | Voir [NVD est lent ou limite le débit](#nvd-est-lent-ou-limite-le-d%C3%A9bit).                 |
| `results truncated ...`                                                | Voir [Les résultats sont tronqués](#les-r%C3%A9sultats-sont-tronqu%C3%A9s).                    |
| `catalogue unavailable; known-exploited status not checked` (CISA KEV) | Voir [Le catalogue CISA KEV n'est pas disponible](#le-catalogue-cisa-kev-nest-pas-disponible). |

> **AVIS :** Ne pas accepter une analyse avec le code de sortie 2 comme un
> résultat propre. L'absence de résultat ne prouve pas que le composant n'a
> aucune vulnérabilité.

### OSV.dev ou NVD est injoignable

**Symptôme :** Des lacunes d'analyse avec la raison `could not connect`,
`request timed out` ou `request failed`, suivies de lacunes avec la raison
`not queried: OSV.dev unreachable or not responding` ou
`not queried: NVD unreachable or not responding`. Le code de sortie est 2.

**Cause :** L'hôte ne peut pas ouvrir de connexion HTTPS vers `api.osv.dev` ou
`services.nvd.nist.gov`. Après 3 échecs consécutifs parce qu'un hôte est
injoignable, bomscan cesse d'interroger ce service. Il enregistre les composants
restants comme lacunes. Cela évite qu'un job de CI attende de nombreux délais
d'expiration.

**Remède :**

1. Vérifier que l'hôte peut résoudre et joindre les services :

   ```bash
   curl -sS -o /dev/null -w '%{http_code}\n' https://api.osv.dev/v1/query \
     -H 'Content-Type: application/json' -d '{}'
   curl -sS -o /dev/null -w '%{http_code}\n' \
     'https://services.nvd.nist.gov/rest/json/cves/2.0?resultsPerPage=1'
   ```

   Tout code de statut HTTP montre que la connexion fonctionne. `000` montre que
   la connexion a échoué.

2. Vérifier que le pare-feu autorise le port TCP 443 sortant vers ces hôtes.

3. Vérifier la résolution DNS et le chemin réseau. Voir
   [Diagnostic Linux au niveau de l'hôte](#diagnostic-linux-au-niveau-de-lh%C3%B4te).

4. Si l'hôte n'a pas d'accès à Internet, utiliser une analyse hors ligne. Voir
   [Défaillances de la base hors ligne](#d%C3%A9faillances-de-la-base-hors-ligne).

### TLS échoue derrière un proxy d'inspection

**Symptôme :** Toutes les requêtes en ligne échouent avec `request failed` ou
`could not connect`, mais `curl` vers la même URL fonctionne sur le même hôte.

**Cause :** bomscan ne fait confiance qu'aux certificats racines Mozilla
intégrés au binaire. Il n'utilise pas le magasin de certificats du système
d'exploitation. Un équipement réseau qui inspecte le TLS et signe les
certificats avec une autorité de certification privée n'est pas de confiance. Il
est impossible d'ajouter une autorité de certification à bomscan.

**Remède :**

1. Demander à l'administrateur réseau d'exclure `api.osv.dev`,
   `services.nvd.nist.gov` et `www.cisa.gov` de l'inspection TLS.
2. Si ce n'est pas possible, exécuter l'analyse sur un hôte avec un accès direct
   à Internet, ou utiliser une analyse hors ligne.

### NVD est lent ou limite le débit

**Symptôme :** L'analyse dure longtemps quand beaucoup de composants vont vers
NVD. Ou des lacunes d'analyse ont la raison
`rate limited (HTTP 429); set BOMSCAN_NVD_API_KEY or retry later` ou
`HTTP 403; check BOMSCAN_NVD_API_KEY or retry later`.

**Cause :** NVD limite le débit des requêtes. bomscan envoie une requête à la
fois :

| Condition                         | Délai entre les requêtes |
| --------------------------------- | ------------------------ |
| Pas de clé d'API NVD              | 6,5 s                    |
| `BOMSCAN_NVD_API_KEY` est définie | 0,65 s                   |

bomscan essaie chaque page jusqu'à 3 fois après un HTTP 429, une erreur serveur
(5xx) ou un délai d'expiration. Un HTTP 403 indique en général une clé d'API que
NVD n'accepte pas. Si la clé est vide ou contient des caractères non valides
dans un en-tête HTTP, bomscan affiche ce message :

```text
Warning: BOMSCAN_NVD_API_KEY is empty or contains invalid characters; querying NVD without an API key.
```

**Remède :**

1. Obtenir une clé d'API auprès de NVD.

2. Définir la clé dans l'environnement de l'analyse :

   ```bash
   export BOMSCAN_NVD_API_KEY='<your-key>'
   ```

3. Vérifier que la clé ne contient ni espace ni saut de ligne.

4. Ajouter une PURL à chaque composant qui en a une. Les composants avec une
   PURL d'un type que couvre OSV.dev vont vers OSV.dev, pas vers NVD.

5. N'utiliser `--nvd` que s'il faut interroger NVD pour tous les composants.

> **AVIS :** Garder la clé d'API NVD secrète. Ne pas l'écrire dans un fichier de
> CI, un script ou un journal. Utiliser le magasin de secrets du système de CI.

### Les résultats sont tronqués

**Symptôme :** Une lacune d'analyse avec l'une de ces raisons :

```text
results truncated (more than 10 result pages)
results truncated (<n> of <total> CVEs read); add a CPE to this SBOM entry to narrow the lookup
```

La première raison vient d'OSV.dev, la seconde de NVD.

**Cause :** La requête a donné plus de résultats que bomscan n'en lit pour un
composant. Pour NVD, cela arrive surtout avec une recherche par mot-clé : un
composant sans CPE est cherché par son nom, et un nom courant correspond à de
nombreuses CVE. bomscan garde les résultats lus, mais enregistre le composant
comme lacune.

**Remède :**

1. Ajouter une CPE au composant dans le SBOM (champ `cpe` en CycloneDX,
   référence externe en SPDX).
2. Ajouter une PURL au composant s'il en a une.
3. Exécuter de nouveau l'analyse.

### Le catalogue CISA KEV n'est pas disponible

**Symptôme :** Une lacune d'analyse
`[CISA KEV]: catalogue unavailable; known-exploited status not checked`.

**Cause :** bomscan n'a pas pu télécharger ou lire le catalogue CISA des
vulnérabilités exploitées connues depuis `www.cisa.gov`. Sans le catalogue, le
rapport ne peut pas indiquer quels résultats sont connus comme exploités.
bomscan n'enregistre cette lacune que si l'analyse a des résultats.

**Remède :**

1. Vérifier que l'hôte peut joindre le catalogue :

   ```bash
   curl -sS -o /dev/null -w '%{http_code}\n' \
     https://www.cisa.gov/sites/default/files/feeds/known_exploited_vulnerabilities.json
   ```

2. Si le résultat n'est pas `200`, relancer l'analyse plus tard.

### Les composants Debian ou Ubuntu ne sont pas vérifiés

**Symptôme :**

```text
Note: <n> Debian/Ubuntu component(s) have no source package information (no usable `upstream` qualifier) and no findings. ...
```

Le code de sortie ne change pas.

**Cause :** OSV.dev enregistre les vulnérabilités Debian et Ubuntu sous le nom
du paquet source. La PURL du composant ne donne que le nom du paquet binaire et
n'a pas de qualificatif `upstream`. Pour un nom qu'il ne connaît pas, OSV.dev
peut répondre « aucune vulnérabilité ».

**Remède :** Générer le SBOM avec un générateur qui écrit le qualificatif
`upstream` dans les PURL Debian et Ubuntu, par exemple
`pkg:deb/debian/libssl3@3.0.11-1~deb12u2?upstream=openssl`.

## Défaillances de la base hors ligne

`bomscan scan --offline` utilise la base SQLite locale `~/.bomscan/vuln.db`. Le
répertoire vient de la variable d'environnement `HOME`. Pour lire un autre
fichier de base, passez-le avec `--db`, par exemple
`bomscan scan --offline --db /srv/bomscan/vuln.db sbom.json`. Les vérifications
ci-dessous s'appliquent alors à ce fichier. `--db` sans `--offline` est une
erreur d'utilisation (code de sortie 2).

### La base n'existe pas

**Symptôme :**

```text
Error: Database error: Local vulnerability database not found at <path>. Run 'bomscan db update' first.
```

Le code de sortie est 1.

**Cause :** Le fichier `~/.bomscan/vuln.db` n'existe pas pour l'utilisateur qui
exécute l'analyse. Un runner de CI ou un compte de service a souvent un `HOME`
différent de celui du compte qui a créé la base.

**Remède :**

1. Afficher l'emplacement attendu :

   ```bash
   bomscan db info
   ```

2. Exécuter l'une de ces étapes :

   - Sur un hôte avec accès à Internet, exécuter `bomscan db update`.
   - Sur un hôte sans accès à Internet, importer une base exportée (voir
     [L'import rejette le fichier](#limport-rejette-le-fichier)).

3. Exécuter l'analyse avec le même utilisateur et le même `HOME`.

### La base est trop ancienne

**Symptôme :**

```text
Error: Vulnerability database is <n> days old (last updated >30 days ago).
Run 'bomscan db update' to refresh, or pass --allow-stale to override.
```

Le code de sortie est 2.

De 7 à 29 jours, bomscan affiche seulement
`Warning: Vulnerability database is <n> days old. Run 'bomscan db update' to refresh.`

**Cause :** La valeur `last_updated` de la base date de 30 jours ou plus. Une
base ancienne ne contient pas les nouvelles vulnérabilités.

**Remède :**

1. Mettre à jour la base :

   ```bash
   bomscan db update
   ```

2. Sur un hôte isolé, importer un nouvel export.

3. N'utiliser `--allow-stale` que si l'absence des nouvelles vulnérabilités dans
   le résultat est acceptée. Consigner cette décision.

### La mise à jour est incomplète

**Symptôme :** `bomscan db update` affiche des lignes comme
`FAILED: request timed out`, `FAILED: HTTP <code>` ou
`FAILED: results truncated (more than 10 result pages)`, puis
`Warning: UPDATE INCOMPLETE` avec la liste des paquets en échec, et se termine
avec le code de sortie 2.

**Cause :** Au moins un paquet de départ n'a pas pu être récupéré jusqu'à sa
dernière page de résultats. bomscan garde les avis lus, mais ne modifie pas
`last_updated` : `bomscan db info` affiche la date précédente sous
`Last updated` et les paquets en échec sous `Seed packages`. Un réseau lent peut
provoquer des dépassements de délai : chaque requête dispose de 30 secondes.

**Remède :**

1. Lire la liste des paquets en échec.
2. Si une raison est `could not connect`, `request timed out` ou `HTTP`,
   corriger le problème réseau (voir
   [OSV.dev ou NVD est injoignable](#osvdev-ou-nvd-est-injoignable)).
3. Exécuter de nouveau `bomscan db update`.
4. Vérifier que `bomscan db info` affiche `(complete)` après `Last attempt`.

> **AVIS :** La base hors ligne couvre moins qu'une analyse en ligne. Les
> composants absents de la base ne donnent aucun résultat. Un résultat hors
> ligne propre n'est pas une analyse complète.

### Le répertoire personnel est inconnu

**Symptôme :** `Error: Could not determine home directory (HOME not set)`. Le
code de sortie est 1.

**Cause :** La variable d'environnement `HOME` n'est pas définie. Cela arrive
dans certaines images de conteneur, certains services systemd et certaines
tâches cron.

**Remède :** Définir `HOME` sur un répertoire où l'utilisateur peut écrire :

```bash
export HOME=/var/lib/bomscan
bomscan db info
```

### Le répertoire de la base ne peut pas être créé

**Symptôme :** `Error: Failed to create DB directory: <path>: Permission denied`
ou `Error: Database error: Failed to open DB: <detail>`.

**Cause :** L'utilisateur ne peut pas écrire dans `$HOME`, ou
`~/.bomscan/vuln.db` appartient à un autre utilisateur.

**Remède :**

1. Vérifier le propriétaire et les droits :

   ```bash
   ls -ld "$HOME" "$HOME/.bomscan" "$HOME/.bomscan/vuln.db"
   ```

2. Attribuer le répertoire et le fichier à l'utilisateur qui exécute bomscan, ou
   définir `HOME` sur un répertoire qui appartient à cet utilisateur.

### L'export échoue

**Symptôme :** L'un de ces messages :

```text
Error: Local vulnerability database not found at <path>.
Run 'bomscan db update' first to download vulnerability data.
Error: Failed to copy database from <source> to <target>
```

**Cause :** Il n'y a pas de base locale, ou le chemin cible n'est pas accessible
en écriture.

**Remède :**

1. Exécuter `bomscan db update`.

2. Vérifier que le répertoire cible existe et que l'utilisateur peut y écrire.

3. Exécuter de nouveau l'export :

   ```bash
   bomscan db export bomscan-vuln.db
   ```

### L'import rejette le fichier

**Symptôme :** L'un de ces messages. Le code de sortie est 1.

- `Error: Import file not found: <path>`
- `Error: Database error: File is not a valid SQLite database: <detail>`
- `Error: Database error: Failed to query database schema: <detail>`
- `Error: Invalid bomscan database: missing 'vulnerabilities' table.`
- `Error: Invalid bomscan database: missing 'metadata' table.`
- `Error: Database error: Invalid bomscan database: 'vulnerabilities'`
  `table has unexpected schema: <detail>`

**Cause :** Le fichier n'est pas une base créée par `bomscan db export`, ou le
fichier a été endommagé pendant le transfert.

**Remède :**

1. Vérifier que le fichier a été créé avec `bomscan db export`.

2. Comparer une somme de contrôle du fichier sur l'hôte source et sur l'hôte
   cible :

   ```bash
   sha256sum bomscan-vuln.db
   ```

3. Si les sommes de contrôle diffèrent, transférer de nouveau le fichier.

4. Importer le fichier :

   ```bash
   bomscan db import bomscan-vuln.db
   ```

> **AVIS :** L'import remplace `~/.bomscan/vuln.db`. Exporter d'abord la base
> actuelle s'il faut la conserver.

## Défaillances de l'envoi (`--sync`)

`bomscan scan --sync` envoie le rapport à `POST /api/v1/scans` sur le serveur
indiqué par `--server` ou `BOMSCAN_SERVER_URL`. Toutes les erreurs de cette
section donnent le code de sortie 1.

> **AVIS :** Données envoyées à un hôte externe. Sans `--server` ni
> `BOMSCAN_SERVER_URL`, le rapport part vers `https://api.shieldbom.com`. Cet
> hôte ne fait pas partie de ce dépôt. Définir l'URL du serveur à chaque
> utilisation de `--sync`.

### La clé d'API manque

**Symptôme :**

```text
Error: --sync requires an API key. Set --api-key or BOMSCAN_API_KEY environment variable.
Register at your bomscan server: POST /api/v1/auth/register
```

**Cause :** `--sync` a été donné sans `--api-key` et sans `BOMSCAN_API_KEY`.
bomscan s'arrête avant de lire le SBOM.

**Remède :**

1. Obtenir une clé d'API auprès de son serveur (`POST /api/v1/auth/register`).

2. Définir la clé dans l'environnement :

   ```bash
   export BOMSCAN_API_KEY='<your-key>'
   ```

3. Exécuter de nouveau l'analyse.

### Le serveur refuse la clé d'API

**Symptôme :** `Error: Authentication failed: invalid API key`.

**Cause :** Le serveur a répondu HTTP 401. La clé est inconnue de ce serveur,
révoquée, ou contient des caractères en trop.

**Remède :**

1. Vérifier que `--server` pointe vers le serveur qui a émis la clé.
2. Vérifier que la clé commence par `sk_live_` et ne contient ni espace ni saut
   de ligne.
3. En cas de perte de la clé, s'enregistrer de nouveau. Le serveur n'affiche une
   clé qu'une seule fois.

### Le serveur est injoignable

**Symptôme :** `Error: Failed to connect to bomscan server`, suivi de la cause.

**Cause :** L'URL est incorrecte, le serveur est arrêté, ou un pare-feu bloque
la connexion. L'URL doit contenir le schéma, par exemple
`http://bomscan.example.internal:3000`.

**Remède :**

1. Vérifier que le serveur fonctionne :

   ```bash
   curl -sS http://bomscan.example.internal:3000/health
   ```

   La réponse correcte est `ok`.

2. Vérifier que l'URL de `--server` a le bon schéma, le bon hôte et le bon port.

3. Avec `https://`, vérifier que le certificat du proxy inverse est signé par
   une autorité de certification publique. bomscan ne fait confiance qu'aux
   certificats racines Mozilla intégrés.

### Le serveur rejette le rapport

**Symptôme :** `Error: Server returned <status>: <body>`.

**Cause :** Le serveur a répondu avec un statut qui n'est ni 2xx ni 401.

**Remède :** Chercher le statut dans
[Référence des statuts HTTP](#r%C3%A9f%C3%A9rence-des-statuts-http). Une cause
fréquente est `413 Payload Too Large` : le serveur accepte un corps de requête
de 2 Mio au plus, et le rapport d'un grand SBOM peut être plus gros. Dans ce
cas, diviser le SBOM et envoyer chaque rapport.

### La réponse est illisible

**Symptôme :** `Error: Failed to parse server response`.

**Cause :** Le serveur a répondu 2xx, mais le corps n'est pas le JSON attendu.
L'URL peut pointer vers un autre service, par exemple une page web d'un proxy
inverse.

**Remède :** Vérifier que `--server` pointe vers `bomscan-server` et non vers un
autre service.

## Défaillances du serveur

`bomscan-server` écoute sur `0.0.0.0:3000` en HTTP non chiffré. Il ouvre le
fichier SQLite `bomscan-server.db` dans son répertoire de travail et le crée
s'il n'existe pas. L'adresse, le port et le nom du fichier sont fixés dans le
code. Définir `RUST_LOG=info` pour voir le message de démarrage
`bomscan server listening on 0.0.0.0:3000`.

### Le port 3000 est occupé

**Symptôme :** Le serveur s'arrête immédiatement avec
`Error: Address already in use` et un numéro d'erreur du système d'exploitation.

**Cause :** Un autre processus (ou un second `bomscan-server`) utilise le port
TCP 3000.

**Remède :**

1. Trouver le processus qui utilise le port :

   ```bash
   ss -ltnp 'sport = :3000'
   ```

2. Arrêter ce processus, ou le déplacer sur un autre port.

3. Démarrer de nouveau `bomscan-server`.

Le port est fixe. Pour publier l'API sur un autre port, placer un proxy inverse
ou un mappage de port de conteneur devant le serveur.

### Le fichier de base ne peut pas être ouvert

**Symptôme :** Le serveur s'arrête immédiatement avec un message `Error:` de
SQLite, par exemple `unable to open database file` ou
`attempt to write a readonly database`.

**Cause :** L'utilisateur du service ne peut pas écrire dans le répertoire de
travail ou dans `bomscan-server.db`. SQLite crée aussi des fichiers de journal à
côté du fichier de base, donc le répertoire doit être accessible en écriture.

**Remède :**

1. Trouver le répertoire de travail du service. Pour un service systemd, lire
   `WorkingDirectory=` :

   ```bash
   systemctl show -p WorkingDirectory bomscan-server.service
   ```

2. Vérifier le propriétaire et les droits :

   ```bash
   ls -ld /var/lib/bomscan /var/lib/bomscan/bomscan-server.db
   ```

3. Attribuer le répertoire et le fichier à l'utilisateur du service.

4. Si l'hôte utilise SELinux, rechercher les refus AVC (voir
   [Contrôle d'accès obligatoire et filtrage des appels système](#contr%C3%B4le-dacc%C3%A8s-obligatoire-et-filtrage-des-appels-syst%C3%A8me)).

5. Démarrer de nouveau le serveur.

Dans cet exemple, `/var/lib/bomscan` est le répertoire de travail et
`bomscan-server.service` est le nom de l'unité. Utiliser les valeurs de son
installation.

> **AVIS :** Ne pas démarrer le serveur par erreur depuis un autre répertoire.
> Le serveur crée alors un nouveau `bomscan-server.db` vide, et les comptes et
> analyses semblent perdus. Ils sont toujours dans l'ancien fichier.

### Une requête bloque toutes les requêtes suivantes

**Symptôme :** Après une requête échouée, le serveur ferme sans réponse la
connexion de chaque requête suivante vers une route de base de données.
`/health` répond toujours `ok`.

**Cause :** Le serveur utilise une seule connexion SQLite derrière un verrou. Si
un gestionnaire de requête s'arrête de façon inattendue en tenant le verrou, le
verrou devient inutilisable pour toutes les requêtes suivantes.

**Remède :**

1. Chercher la première erreur dans le journal du serveur (voir
   [Lire le journal systemd](#lire-le-journal-systemd)).
2. Redémarrer le serveur.
3. Signaler la première erreur avec la requête qui l'a provoquée.

### Référence des statuts HTTP

| Statut | Corps                                      | Cause                                                     | Remède                                                                       |
| ------ | ------------------------------------------ | --------------------------------------------------------- | ---------------------------------------------------------------------------- |
| 400    | `{"error":"invalid email"}`                | `email` est vide ou ne contient pas `@`                   | Envoyer une adresse valide.                                                  |
| 400    | `{"error":"email already registered"}`     | L'adresse a déjà un compte                                | Utiliser la clé existante. Le serveur n'affiche une clé qu'une seule fois.   |
| 400    | texte brut                                 | Le corps n'est pas du JSON valide                         | Vérifier que le corps est du JSON valide.                                    |
| 401    | `{"error":"missing Authorization header"}` | Pas d'en-tête `Authorization`                             | Envoyer `Authorization: Bearer <api_key>`.                                   |
| 401    | `{"error":"invalid Authorization format"}` | L'en-tête ne commence pas par `Bearer` suivi d'une espace | Envoyer `Authorization: Bearer <api_key>`.                                   |
| 401    | `{"error":"invalid or revoked API key"}`   | La clé est inconnue ou révoquée                           | Utiliser une clé valide.                                                     |
| 401    | erreur JSON                                | Chemin inconnu, envoyé sans clé valide                    | Envoyer une clé valide, puis vérifier le chemin.                             |
| 404    | vide                                       | Chemin inconnu, envoyé avec une clé valide                | Vérifier que le chemin commence par `/api/v1/` et est bien orthographié.     |
| 404    | `{"error":"scan <id> not found"}`          | L'analyse n'existe pas ou appartient à un autre compte    | Utiliser un identifiant issu de `GET /api/v1/scans` du même compte.          |
| 405    | vide, en-tête `Allow`                      | Le chemin est connu, mais pas la méthode                  | Utiliser une méthode de l'en-tête `Allow`.                                   |
| 413    | texte brut                                 | Le corps dépasse 2 Mio                                    | Réduire le corps. Pour `--sync`, diviser le SBOM.                            |
| 415    | texte brut                                 | `Content-Type` n'est pas `application/json`               | Envoyer `Content-Type: application/json`.                                    |
| 422    | texte brut                                 | JSON valide avec un champ absent ou incorrect             | Envoyer les champs exigés par le point de terminaison (voir `REFERENCE.md`). |
| 500    | `{"error":"<message>"}`                    | Une erreur de base de données                             | Lire le journal du serveur. Vérifier le fichier de base.                     |

La description complète de l'API se trouve dans [REFERENCE.md](../REFERENCE.md).

## Défaillances de la sortie

### Le rapport se termine par `Broken pipe`

**Symptôme :** `bomscan scan` s'arrête avec `Error: Broken pipe (os error 32)`
et le code de sortie 1. Le rapport est tronqué.

**Cause :** Le programme qui lit la sortie l'a fermée avant que bomscan ait fini
d'écrire, par exemple `head`, `less` quitté avant la fin, ou une étape de CI qui
a cessé de lire. bomscan 0.3.8 et les versions antérieures s'arrêtaient dans ce
cas sur une panique (`failed printing to stdout`) avec le code de sortie 101.

**Remède :**

1. Écrire le rapport dans un fichier et lire ce fichier :

   ```bash
   bomscan scan sbom.json --format json > report.json
   ```

2. Si un pipeline doit utiliser le code de sortie, ne pas décider sur ce code
   quand la sortie d'erreur standard affiche `Broken pipe` : le résultat de
   l'analyse n'est pas complet.

## Défaillances de l'initialisation du projet

### `bomscan init` refuse d'écrire un fichier

**Symptôme :** `Error: <path> already exists. Use --force to overwrite.` Le code
de sortie est 1.

**Cause :** `bomscan init` ne remplace pas un fichier existant, par exemple
`bomscan.toml` ou le fichier de workflow de CI.

**Remède :**

1. Comparer le fichier existant avec le fichier que crée `init`.

2. Garder le fichier existant, ou relancer la commande avec `--force` :

   ```bash
   bomscan init --force
   ```

> **AVIS :** `--force` remplace les fichiers existants. Les modifications faites
> dans ces fichiers sont perdues. Valider les fichiers dans le gestionnaire de
> versions avant d'utiliser `--force`.

## Diagnostic Linux au niveau de l'hôte

Pour le dépannage au niveau de l'hôte (CPU, mémoire, disque, réseau, systemd,
noyau), voir [Trouble Shooting Linux](Trouble_Shooting_Linux.md).

## Lire le journal systemd

Pour interroger les journaux des services, du noyau et du démarrage — filtres de
priorité, correspondances de champs, rétention — voir
[Operations & Security Guide journalctl](Operations_&_Security_Guide_journalctl.md).

## Problèmes d'accès SSH

Pour les problèmes de connexion, d'authentification, d'autorisation, de
redirection et de durcissement — y compris les voies de récupération après un
verrouillage — voir
[Operations & Security Guide ssh](Operations_&_Security_Guide_ssh.md).

## Contrôle d'accès obligatoire et filtrage des appels système

Pour le MAC fondé sur les étiquettes — contextes, booléens, étiquettes de port,
refus AVC — voir
[Operations & Security Guide SELinux](Operations_&_Security_Guide_SELinux.md).
Pour le filtrage des appels système — listes d'autorisation, la règle ENOSYS,
profils de conteneur et systemd — voir
[Operations & Security Guide seccomp](Operations_&_Security_Guide_seccomp.md).

## Rotation des journaux

Pour la politique de rotation, les fichiers d'état et le verrouillage, voir
[Operations & Security Guide logrotate](Operations_&_Security_Guide_logrotate.md).

## Références

Spécifications et services :

- [Spécification SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/)
- [Présentation de la spécification CycloneDX](https://cyclonedx.org/specification/overview/)
- [Documentation de l'API OSV.dev](https://google.github.io/osv.dev/api/)
- [API de vulnérabilités NVD 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Demande de clé d'API NVD](https://nvd.nist.gov/developers/request-an-api-key)
- [Catalogue CISA des vulnérabilités exploitées connues (KEV)](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695 : spécification de nommage CPE 2.3](https://csrc.nist.gov/pubs/ir/7695/final)
- [Spécification Package URL (PURL)](https://github.com/package-url/purl-spec)
- [Aide-mémoire OWASP sur la prévention des entités externes XML](https://cheatsheetseries.owasp.org/cheatsheets/XML_External_Entity_Prevention_Cheat_Sheet.html)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Bibliothèques et outils :

- [tracing-subscriber `EnvFilter` (syntaxe de `RUST_LOG`)](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
- [axum `DefaultBodyLimit` (limite de 2 Mio du corps de requête)](https://docs.rs/axum/latest/axum/extract/struct.DefaultBodyLimit.html)
- [Codes de résultat et d'erreur de SQLite](https://www.sqlite.org/rescode.html)
- [Manuel de curl](https://curl.se/docs/manpage.html)
- [Page de manuel ss(8)](https://man7.org/linux/man-pages/man8/ss.8.html)
- [Manuel de systemctl](https://www.freedesktop.org/software/systemd/man/latest/systemctl.html)
- [GNU coreutils : utilitaires SHA-2 (`sha256sum`)](https://www.gnu.org/software/coreutils/manual/html_node/sha2-utilities.html)
- [GNU coreutils : appel de `ls`](https://www.gnu.org/software/coreutils/manual/html_node/ls-invocation.html)
- [Manuel de GNU grep](https://www.gnu.org/software/grep/manual/grep.html)
- [Page de manuel file(1)](https://man7.org/linux/man-pages/man1/file.1.html)

Documents liés dans ce dépôt :

- [Référence de bomscan : commandes, options et API HTTP](../REFERENCE.md)
- [Guide de l'utilisateur](User_Guide.md)
- [Guide de l'administrateur](Administrator_Guide.md)
- [arc42, section 11 : risques et dette technique](arc42/en/11-risks-and-technical-debt.md)
- [Trouble Shooting Linux](Trouble_Shooting_Linux.md)
