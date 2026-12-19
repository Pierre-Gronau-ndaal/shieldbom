# Guide d'administration de bomscan

[English](Administrator_Guide.md), [Deutsch](Administrator_Guide.de.md),
Français, [Español](Administrator_Guide.es.md),
[Italiano](Administrator_Guide.it.md)

Ce guide décrit la compilation, l'installation, la configuration et
l'exploitation de bomscan 0.3.9. Il couvre la commande `bomscan` et l'API HTTP
`bomscan-server`. Il couvre aussi la sauvegarde, la restauration et la gestion
des clés d'API.

Toutes les options, valeurs par défaut et champs d'API figurent dans la
[référence](../REFERENCE.md). L'analyse d'un SBOM est décrite dans le
[guide utilisateur](User_Guide.md). Les causes des pannes sont décrites dans le
[guide de dépannage](Troubleshooting_Guide.md).

## Messages de sécurité

Lire ces messages avant d'installer `bomscan-server`. Les messages s'appliquent
à l'ensemble de ce guide.

**AVIS :** Trafic réseau non chiffré. `bomscan-server` utilise du HTTP simple
sur `0.0.0.0:3000`. Les clés d'API et les rapports d'analyse sont lisibles sur
le réseau. Placer le serveur derrière un proxy inverse qui termine TLS. Bloquer
le port 3000 pour tous les autres hôtes.

**AVIS :** Inscription ouverte. Tout client qui atteint le serveur peut créer un
compte et une clé d'API. Le serveur n'a ni limitation de débit ni vérification
de l'adresse e-mail. Ne laisser que des clients de confiance se connecter au
serveur.

**AVIS :** Aucune API de révocation des clés. Le serveur n'a aucun point de
terminaison qui révoque ou renouvelle une clé d'API. Pour révoquer une clé,
modifier la base de données à la main. Voir
[Révoquer une clé d'API](#r%C3%A9voquer-une-cl%C3%A9-dapi).

## Composants

| Composant        | Type              | Données                                                             |
| ---------------- | ----------------- | ------------------------------------------------------------------- |
| `bomscan`        | Commande          | Données de vulnérabilités locales dans `~/.bomscan/`                |
| `bomscan-server` | API HTTP          | Fichier SQLite `bomscan-server.db`                                  |
| `bomscan-core`   | Bibliothèque Rust | Aucune. Les deux programmes ci-dessus utilisent cette bibliothèque. |

La commande `bomscan` n'a pas besoin du serveur. Le serveur n'est nécessaire que
pour `bomscan scan --sync`, qui envoie les rapports d'analyse à un serveur.

## Plateformes prises en charge

La release GitLab contient des binaires `bomscan` précompilés pour ces cibles :

| Système | Architecture | Triplet cible                |
| ------- | ------------ | ---------------------------- |
| Linux   | x86_64       | `x86_64-unknown-linux-musl`  |
| Linux   | arm64        | `aarch64-unknown-linux-musl` |
| macOS   | x86_64       | `x86_64-apple-darwin`        |
| macOS   | arm64        | `aarch64-apple-darwin`       |
| Windows | x86_64       | `x86_64-pc-windows-gnu`      |
| Windows | arm64        | `aarch64-pc-windows-gnullvm` |

Le workflow `release.yml` du miroir GitHub produit des archives pour
`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-musl`, `aarch64-apple-darwin`
et `x86_64-pc-windows-msvc`.

La CI exécute les tests uniquement sur `ubuntu-latest`. Les autres cibles se
compilent depuis les sources partout où Rust et un compilateur C sont
disponibles. Ces cibles ne sont pas testées.

Les commandes `db` et les analyses hors ligne trouvent les données locales par
la variable d'environnement `HOME`. Sans `HOME`, ces commandes échouent. Sous
Windows, définir `HOME` avant de les utiliser.

## Déploiement

### Prérequis

- Git.
- Une chaîne d'outils Rust avec Cargo. La CI utilise la chaîne stable actuelle.
  Le workspace ne déclare aucune version minimale de Rust.
- Un compilateur C. Le SQLite embarqué et le fournisseur TLS `ring` contiennent
  du code C.
- Sous Linux, `readelf` de GNU binutils, pour le contrôle de durcissement.

### Compiler la commande depuis les sources

1. Récupérer le code source :

   ```bash
   git clone https://gitlab.com/vPierre/ndaal_public_bomscan.git
   cd ndaal_public_bomscan
   ```

2. Compiler la commande `bomscan` :

   ```bash
   cargo build --release --locked -p bomscan
   ```

3. Vérifier que le binaire démarre :

   ```bash
   ./target/release/bomscan --version
   ```

4. Vérifier que la sortie est `bomscan 0.3.9`.

5. Facultatif : installer le binaire dans `$HOME/.cargo/bin` :

   ```bash
   cargo install --locked --path crates/bomscan-cli
   ```

### Compiler le serveur depuis les sources

La release GitLab et crates.io ne contiennent pas le serveur. Compiler le
serveur depuis les sources.

1. Dans le répertoire des sources, compiler le serveur :

   ```bash
   cargo build --release --locked -p bomscan-server
   ```

2. Copier `target/release/bomscan-server` sur l'hôte du serveur.

### Installer un binaire publié

Le dépôt principal est
[vPierre/ndaal_public_bomscan sur GitLab](https://gitlab.com/vPierre/ndaal_public_bomscan).
Le dépôt sur GitHub est un miroir. Les releases GitLab sont les releases de
référence. Utiliser l'une de ces procédures.

Pour installer depuis crates.io, exécuter cette commande. Cargo compile le
binaire depuis les sources : les prérequis ci-dessus sont donc nécessaires :

```bash
cargo install bomscan --locked
```

Pour installer le binaire précompilé avec
[cargo-binstall](https://github.com/cargo-bins/cargo-binstall), exécuter cette
commande. `cargo binstall` ne vérifie pas les fichiers de somme de contrôle :

```bash
cargo binstall bomscan
```

Pour télécharger et vérifier le binaire précompilé :

1. Définir la version et le triplet cible de l'hôte :

   ```bash
   version=0.3.9
   target=x86_64-unknown-linux-musl
   base="https://gitlab.com/vPierre/ndaal_public_bomscan/-/releases/v${version}/downloads"
   ```

2. Télécharger le binaire et la liste des sommes de contrôle :

   ```bash
   curl -fLO "${base}/bomscan-${version}-${target}"
   curl -fLO "${base}/bomscan-${version}-SHA256SUMS.txt"
   ```

3. Vérifier le binaire. Sous macOS, utiliser `shasum -a 256 -c -` au lieu de
   `sha256sum -c -` :

   ```bash
   grep " bomscan-${version}-${target}\$" "bomscan-${version}-SHA256SUMS.txt" | sha256sum -c -
   ```

4. Vérifier que la sortie se termine par `OK`. Sinon, ne pas utiliser le
   binaire.

5. Installer le binaire :

   ```bash
   install -m 0755 "bomscan-${version}-${target}" "$HOME/.cargo/bin/bomscan"
   ```

Sous Windows, le binaire porte le suffixe `.exe`. Chaque binaire a aussi les
fichiers de somme de contrôle `.sha-256`, `.sha-512`, `.sha3-512`, `.blake3-512`
et `.shake256-512`. L'outillage de release est décrit dans
[release/README.md](../release/README.md).

Le workflow `.github/workflows/release.yml` du miroir GitHub produit des
archives tar et zip lors de l'envoi d'une étiquette `v*`. Il ne publie ni sommes
de contrôle ni signatures. Utiliser plutôt la release GitLab.

### Durcissement des binaires

La compilation de publication a ces réglages :

| Réglage                    | Source                           | Résultat                                             |
| -------------------------- | -------------------------------- | ---------------------------------------------------- |
| mimalloc, mode `secure`    | `Cargo.toml`, les deux `main.rs` | Pages de garde et listes libres chiffrées            |
| `panic = "abort"`          | `[profile.release]`              | Une panique arrête le processus                      |
| `overflow-checks = true`   | `[profile.release]`              | Un dépassement d'entier provoque une panique         |
| `relro-level=full`         | `.cargo/config.toml`             | Full RELRO sur toutes les cibles Linux               |
| `-z noexecstack`           | `.cargo/config.toml`             | Pile non exécutable (NX) sur toutes les cibles Linux |
| `-static-pie`              | `.cargo/config.toml`             | PIE sur les cibles musl                              |
| `-fstack-protector-strong` | `.cargo/config.toml`, `[env]`    | Canaris de pile dans le code C sur les cibles Linux  |

Les options ne s'appliquent que lorsque Cargo compile pour un triplet cible
Linux. Vérifier le durcissement de chaque binaire Linux avant de le déployer :

1. Lancer le contrôle sur les binaires :

   ```bash
   bash scripts/verify_elf_hardening.sh --no-emoji \
     target/release/bomscan target/release/bomscan-server
   ```

2. Vérifier que le code de sortie est 0. Le code 1 signifie que PIE, Full RELRO
   ou NX manque. Le code 2 signifie que `readelf` manque.

3. Si le code de sortie n'est pas 0, ne pas déployer le binaire.

Les options du script sont décrites dans
[verify_elf_hardening.README.md](../scripts/verify_elf_hardening.README.md).

## Référence de configuration

Cette section donne un résumé. Les listes complètes figurent dans la
[référence](../REFERENCE.md).

### Variables d'environnement

| Variable              | Utilisée par                | Rôle                                                    |
| --------------------- | --------------------------- | ------------------------------------------------------- |
| `BOMSCAN_API_KEY`     | `scan --sync`               | Valeur par défaut de `--api-key`                        |
| `BOMSCAN_SERVER_URL`  | `scan --sync`               | Valeur par défaut de `--server`                         |
| `BOMSCAN_NVD_API_KEY` | `scan`                      | Clé d'API NVD. Réduit le délai entre les requêtes.      |
| `HOME`                | `scan --offline`, `db`      | Répertoire parent de `.bomscan/vuln.db`                 |
| `RUST_LOG`            | `bomscan`, `bomscan-server` | Filtre de journalisation, par exemple `info` ou `debug` |

### Réglages du serveur

`bomscan-server` n'a aucune option de ligne de commande et ne lit aucun fichier
de configuration. Le fichier `crates/bomscan-server/src/main.rs` fixe ces
valeurs :

| Réglage          | Valeur                                                    |
| ---------------- | --------------------------------------------------------- |
| Adresse d'écoute | `0.0.0.0:3000`, HTTP simple                               |
| Base de données  | `bomscan-server.db` dans le répertoire de travail courant |
| Corps de requête | 2 Mio au plus. Un corps plus grand donne HTTP 413.        |
| Journalisation   | `RUST_LOG`, sortie sur stdout                             |

Pour changer l'adresse ou le port, il faut modifier le code source.

### Fichiers de configuration

`bomscan init` écrit `bomscan.toml`. En version 0.3.9, `bomscan` ne lit pas ce
fichier. Tous les réglages viennent des options et des variables
d'environnement.

### Serveur par défaut de la commande

La valeur par défaut de `--server` est `https://api.shieldbom.com`. Cet hôte ne
fait pas partie de ce dépôt.

> **AVIS :** Données envoyées à un hôte externe. Sans `--server` ni
> `BOMSCAN_SERVER_URL`, `scan --sync` envoie le rapport complet à
> `https://api.shieldbom.com`. Sur chaque hôte qui utilise `--sync`, définir
> `BOMSCAN_SERVER_URL` sur l'URL de son propre serveur.

## Exploiter le serveur

### Prérequis du serveur

- Le binaire `bomscan-server`. Voir
  [Compiler le serveur depuis les sources](#compiler-le-serveur-depuis-les-sources).
- Un répertoire pour la base de données. L'utilisateur du service doit pouvoir y
  écrire.
- Un proxy inverse qui termine TLS, par exemple nginx.
- Un pare-feu qui bloque le port TCP 3000 pour tous les hôtes sauf le proxy.

### Démarrer le serveur

Le serveur crée `bomscan-server.db` dans le répertoire de travail courant. Le
répertoire de travail détermine donc l'emplacement de la base de données.

1. Aller dans le répertoire des données :

   ```bash
   cd /var/lib/bomscan-server
   ```

2. Démarrer le serveur avec le niveau de journalisation `info` :

   ```bash
   RUST_LOG=info /usr/local/bin/bomscan-server
   ```

3. Vérifier que le journal affiche `bomscan server listening on 0.0.0.0:3000`.

4. Dans un second terminal, interroger le point de terminaison de santé :

   ```bash
   curl http://127.0.0.1:3000/health
   ```

5. Vérifier que la sortie est `ok`.

Le serveur n'a pas d'arrêt ordonné. Pour arrêter le serveur, envoyer `SIGINT` ou
`SIGTERM`.

### Exploiter le serveur comme service systemd

Cette unité est un exemple. Le projet ne la teste pas. `StateDirectory` crée
`/var/lib/bomscan-server`, et `WorkingDirectory` y place la base de données.

```ini
[Unit]
Description=bomscan server
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/bomscan-server
Environment=RUST_LOG=info
DynamicUser=yes
StateDirectory=bomscan-server
WorkingDirectory=/var/lib/bomscan-server
UMask=0077
Restart=on-failure
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
PrivateDevices=yes

[Install]
WantedBy=multi-user.target
```

`Restart=on-failure` est important. La compilation de publication arrête le
processus lors d'une panique (`panic = "abort"`). Sans règle de redémarrage, le
serveur reste arrêté.

### Placer le serveur derrière un proxy inverse TLS

Le serveur écoute sur toutes les interfaces. Seule une modification du code
source peut changer cela. Le pare-feu et le proxy doivent donc protéger le
serveur.

Cet exemple nginx montre une configuration de proxy pour les étapes ci-dessous.
Adapter le nom d'hôte, les chemins des certificats et le réseau autorisé.

```nginx
server {
    listen 443 ssl;
    server_name bomscan.example.com;
    ssl_certificate     /etc/ssl/bomscan/fullchain.pem;
    ssl_certificate_key /etc/ssl/bomscan/privkey.pem;
    client_max_body_size 2m;

    location = /api/v1/auth/register {
        allow 192.0.2.0/24;
        deny  all;
        proxy_pass http://127.0.0.1:3000;
    }

    location / {
        proxy_pass http://127.0.0.1:3000;
    }
}
```

1. Configurer le pare-feu pour bloquer le port TCP 3000 pour tous les hôtes sauf
   le proxy.

2. Configurer le proxy pour terminer TLS et transmettre les requêtes au port
   3000\.

3. Dans le proxy, fixer la taille maximale du corps de requête à 2 Mio ou moins.
   Le serveur refuse les corps plus grands.

4. Facultatif : dans le proxy, limiter l'accès à `POST /api/v1/auth/register`.
   Par exemple, n'autoriser que le réseau des administrateurs.

5. Depuis un client, interroger le point de terminaison de santé via le proxy :

   ```bash
   curl https://bomscan.example.com/health
   ```

6. Vérifier que la sortie est `ok`.

7. Depuis un hôte qui n'est pas le proxy, vérifier qu'une connexion au port 3000
   échoue.

## Exploitation courante

### Contrôler la mise à jour automatique

Depuis la version 0.3.7, `bomscan` peut se remplacer par une release plus
récente depuis le serveur de releases GitLab. Cela se produit uniquement quand
un utilisateur exécute `bomscan --self-update`. Aucune mise à jour n'a lieu en
arrière-plan.

Pour interdire la mise à jour automatique sur un hôte, définir cette variable
pour tous les utilisateurs, par exemple dans `/etc/environment` :

```bash
BOMSCAN_NO_SELF_UPDATE=1
```

`bomscan --self-update` refuse alors avec le code de sortie 3.
`bomscan --check-update` reste disponible ; il ne modifie rien. Utiliser ce
réglage quand un gestionnaire de paquets ou un outil de gestion de configuration
gère le binaire.

Pour vérifier depuis un script si une nouvelle release existe, utiliser le code
de sortie :

```bash
bomscan --check-update
case $? in
  0) echo "à jour, ou serveur de mise à jour injoignable" ;;
  10) echo "une release plus récente est disponible" ;;
esac
```

> **ATTENTION :** La mise à jour est vérifiée avec le fichier de sommes SHA-256
> de la même release. Cela prouve l'intégrité, pas l'authenticité. La release
> n'est pas signée. Si l'authenticité est nécessaire, installer depuis les
> sources ou depuis un paquet vérifié.

### Lire les journaux

Les deux programmes écrivent leurs journaux sur stdout via `tracing`. `RUST_LOG`
définit le filtre. Sans `RUST_LOG`, seules les erreurs sont écrites.

| `RUST_LOG` | Résultat                                                          |
| ---------- | ----------------------------------------------------------------- |
| non défini | Erreurs seulement. Le serveur n'écrit aucun message de démarrage. |
| `info`     | En plus, le message de démarrage du serveur                       |
| `debug`    | Plus de détails, aussi des bibliothèques                          |

Le serveur n'écrit pas une ligne de journal par requête. Pour enregistrer les
requêtes, utiliser le journal d'accès du proxy inverse.

Si le serveur tourne comme service systemd, lire le journal avec cette
commande :

```bash
journalctl -u bomscan-server.service
```

### Surveiller le serveur

1. Envoyer une requête au point de terminaison de santé :

   ```bash
   curl http://127.0.0.1:3000/health
   ```

2. Vérifier que la sortie est `ok` et que le statut HTTP est 200.

3. Si la requête échoue, lire le journal et redémarrer le serveur.

Le serveur utilise une seule connexion SQLite pour toutes les requêtes. Le
serveur traite les requêtes l'une après l'autre. Une requête lente retarde
toutes les autres.

### Mettre à jour les données de vulnérabilités hors ligne

Les analyses hors ligne utilisent le fichier local `~/.bomscan/vuln.db`. Une
analyse hors ligne donne un avertissement quand les données ont 7 jours ou plus.
Elle s'arrête avec le code de sortie 2 quand les données ont 30 jours ou plus,
sauf avec `--allow-stale`.

Effectuer ces étapes sur un hôte avec une connexion réseau vers `api.osv.dev` :

1. Télécharger les données de vulnérabilités :

   ```bash
   bomscan db update
   ```

2. Afficher l'état des données locales :

   ```bash
   bomscan db info
   ```

3. Vérifier que la ligne `Last updated:` affiche la date du jour et que la ligne
   `Last attempt:` se termine par `(complete)`.

`db update` ne modifie `Last updated:` que si chaque paquet de départ a été
récupéré en entier. Sinon, il liste les paquets en échec sur stderr et se
termine avec le code de sortie 2, ce qu'une tâche planifiée peut détecter. Comme
calendrier, lancer `db update` au moins une fois par semaine.

### Transférer les données de vulnérabilités vers un hôte isolé

1. Sur l'hôte connecté, exporter les données :

   ```bash
   bomscan db export vuln-db.sqlite
   ```

2. Copier `vuln-db.sqlite` sur l'hôte isolé.

3. Sur l'hôte isolé, importer le fichier :

   > **AVIS :** Remplacement des données. L'import remplace
   > `~/.bomscan/vuln.db`. Exporter d'abord les données actuelles s'il faut les
   > conserver.

   ```bash
   bomscan db import vuln-db.sqlite
   ```

4. Vérifier que la sortie affiche `Database imported successfully.`

## Sauvegarde et restauration

### Données à sauvegarder

| Données                           | Emplacement                                       | Contenu                                                |
| --------------------------------- | ------------------------------------------------- | ------------------------------------------------------ |
| Base de données du serveur        | `bomscan-server.db` dans le répertoire du serveur | Comptes, empreintes des clés d'API, rapports d'analyse |
| Données de vulnérabilités locales | `~/.bomscan/vuln.db` de chaque utilisateur        | Données de `db update` ou `db import`                  |

La base de données du serveur est la seule copie des comptes et des rapports
d'analyse. Les données de vulnérabilités locales peuvent être téléchargées de
nouveau avec `db update`.

### Sauvegarder la base de données du serveur

La commande `sqlite3` produit une copie cohérente pendant que le serveur tourne.

1. Aller dans le répertoire des données :

   ```bash
   cd /var/lib/bomscan-server
   ```

2. Faire une copie de la base de données :

   ```bash
   sqlite3 bomscan-server.db ".backup 'bomscan-server.backup.db'"
   ```

3. Contrôler la copie :

   ```bash
   sqlite3 bomscan-server.backup.db "PRAGMA integrity_check;"
   ```

4. Vérifier que la sortie est `ok`.

5. Déplacer la copie vers le stockage de sauvegarde.

> **AVIS :** Données sensibles dans la sauvegarde. La sauvegarde contient les
> adresses e-mail, les empreintes des clés d'API et tous les rapports d'analyse.
> Protéger la sauvegarde avec le même contrôle d'accès que le serveur. Chiffrer
> le stockage de sauvegarde.

Ne pas copier le fichier de base de données avec `cp` pendant que le serveur
tourne. La copie peut être incohérente.

### Restaurer la base de données du serveur

> **AVIS :** Perte de données. La restauration remplace tous les comptes, clés
> d'API et analyses par le contenu de la sauvegarde. Les données écrites après
> la sauvegarde sont perdues. Faire une copie de la base de données actuelle
> avant de commencer.

1. Arrêter le serveur :

   ```bash
   systemctl stop bomscan-server.service
   ```

2. Faire une copie de la base de données actuelle :

   ```bash
   cp /var/lib/bomscan-server/bomscan-server.db /root/bomscan-server.old.db
   ```

3. Copier la sauvegarde dans le répertoire des données :

   ```bash
   cp bomscan-server.backup.db /var/lib/bomscan-server/bomscan-server.db
   ```

4. Démarrer le serveur :

   ```bash
   systemctl start bomscan-server.service
   ```

5. Vérifier que `GET /health` renvoie `ok`.

6. Vérifier qu'une clé d'API connue peut lister ses analyses avec
   `GET /api/v1/scans`.

Le serveur n'a pas de migration de schéma. Ne restaurer qu'une sauvegarde de la
même version de bomscan.

### Sauvegarder les données de vulnérabilités locales

1. Exporter les données :

   ```bash
   bomscan db export vuln-db-backup.sqlite
   ```

2. Pour restaurer les données, importer le fichier :

   ```bash
   bomscan db import vuln-db-backup.sqlite
   ```

Sans sauvegarde, lancer `bomscan db update` pour télécharger de nouveau les
données.

## Gestion des secrets

### Clés d'API du serveur

Le point de terminaison `POST /api/v1/auth/register` crée un compte et une clé
d'API. Le point de terminaison ne demande aucune authentification.

- La clé a la forme `sk_live_` suivi de 40 caractères hexadécimaux. La clé vient
  d'un générateur de nombres aléatoires cryptographiquement sûr.
- Le serveur montre la clé une seule fois, dans la réponse à l'inscription.
- Le serveur ne conserve que l'empreinte SHA-256 de la clé et ses 15 premiers
  caractères (`key_prefix`). Le serveur ne peut pas montrer une clé de nouveau.
- Chaque adresse e-mail ne peut s'inscrire qu'une fois. L'API ne peut pas donner
  une seconde clé à un compte.

Si un utilisateur perd la clé, personne ne peut la récupérer. L'API n'a aucune
fonction pour émettre une clé de remplacement.

### Révoquer une clé d'API

La table `api_keys` a la colonne `revoked_at`. Le serveur refuse une clé quand
cette colonne a une valeur. Aucun point de terminaison et aucune commande
n'écrit cette colonne. Il faut donc écrire la colonne avec `sqlite3`.

> **AVIS :** Perte d'accès. Personne ne peut réutiliser une clé révoquée, et
> l'API ne peut pas émettre de nouvelle clé pour le même compte. Sauvegarder la
> base de données avant de commencer. Voir
> [Sauvegarder la base de données du serveur](#sauvegarder-la-base-de-donn%C3%A9es-du-serveur).

1. Aller dans le répertoire des données :

   ```bash
   cd /var/lib/bomscan-server
   ```

2. Trouver la clé du compte :

   ```bash
   sqlite3 bomscan-server.db \
     "SELECT k.id, k.key_prefix, k.revoked_at FROM api_keys k
      JOIN accounts a ON a.id = k.account_id
      WHERE a.email = 'user@example.com';"
   ```

3. Écrire l'heure de révocation pour l'identifiant de clé de l'étape 2 :

   ```bash
   sqlite3 bomscan-server.db \
     "UPDATE api_keys SET revoked_at = datetime('now')
      WHERE id = 'key_00000000-0000-0000-0000-000000000000';"
   ```

4. Envoyer une requête avec la clé révoquée à `GET /api/v1/scans`.

5. Vérifier que le serveur renvoie HTTP 401 avec `invalid or revoked API key`.

La modification prend effet à la requête suivante. Un redémarrage du serveur
n'est pas nécessaire.

### Clés de la commande

| Secret               | Variable              | Rôle                                     |
| -------------------- | --------------------- | ---------------------------------------- |
| Clé d'API du serveur | `BOMSCAN_API_KEY`     | Authentification pour `scan --sync`      |
| Clé d'API NVD        | `BOMSCAN_NVD_API_KEY` | Requêtes NVD plus rapides pendant `scan` |

Appliquer ces règles aux deux clés :

- Définir les clés comme variables d'environnement ou comme secrets du système
  de CI. Ne pas écrire les clés dans `bomscan.toml`, dans des scripts ou dans le
  dépôt.
- Ne pas utiliser `--api-key` sur un hôte partagé. D'autres utilisateurs peuvent
  lire la ligne de commande dans la liste des processus.
- La commande envoie la clé d'API du serveur dans l'en-tête `Authorization`.
  Utiliser une URL `https://` dans `--server` ou `BOMSCAN_SERVER_URL`.
- La commande envoie la clé d'API NVD uniquement à `services.nvd.nist.gov`. Une
  valeur vide ou invalide donne un avertissement, et la commande ne l'envoie
  pas.

## Limites connues

| Limite                                                       | Conséquence pour l'exploitation                                 |
| ------------------------------------------------------------ | --------------------------------------------------------------- |
| Adresse, port et chemin de la base fixés dans le code source | Utiliser un pare-feu, un proxy et le répertoire de travail      |
| HTTP simple uniquement                                       | Utiliser un proxy inverse TLS                                   |
| Inscription ouverte, sans limitation de débit                | Limiter l'accès dans le proxy ou le pare-feu                    |
| Aucune API pour révoquer ou renouveler les clés              | Révoquer les clés à la main avec `sqlite3`                      |
| Aucune migration de schéma                                   | Restaurer les sauvegardes uniquement dans la même version       |
| Une seule connexion à la base pour toutes les requêtes       | Le serveur traite les requêtes l'une après l'autre              |
| Une panique arrête le processus du serveur                   | Utiliser un gestionnaire de services qui redémarre le serveur   |
| Aucune archive de publication pour le serveur                | Compiler le serveur depuis les sources                          |
| `scan --db` n'est pas lu                                     | Les analyses hors ligne utilisent toujours `~/.bomscan/vuln.db` |

La liste complète des risques figure dans
[Risques et dette technique](arc42/en/11-risks-and-technical-debt.md).

## Références

Documents de ce dépôt :

- [Référence](../REFERENCE.md) : toutes les commandes, options, variables
  d'environnement et champs d'API.
- [Guide utilisateur](User_Guide.md) : analyses, rapports et usage en CI.
- [Guide de dépannage](Troubleshooting_Guide.md) : causes et corrections des
  pannes.
- [Vue de déploiement](arc42/en/07-deployment-view.md) : compilation,
  publication et exploitation dans la documentation d'architecture.
- [Concepts transversaux](arc42/en/08-cross-cutting-concepts.md) : sécurité,
  journalisation et gestion des erreurs.
- [SECURITY.md](../SECURITY.md) : signaler une vulnérabilité.
- [release/README.md](../release/README.md) : l'outillage de release et les
  fichiers de somme de contrôle.

Sources externes :

- [Le livre de Cargo : `cargo build` et `cargo install`](https://doc.rust-lang.org/cargo/)
- [cargo-binstall : installer des binaires Rust précompilés](https://github.com/cargo-bins/cargo-binstall)
- [GNU coreutils : `sha256sum`](https://www.gnu.org/software/coreutils/manual/html_node/sha2-utilities.html)
- [GitLab : les releases](https://docs.gitlab.com/user/project/releases/)
- [Options de génération de code de rustc : `relro-level` et `relocation-model`](https://doc.rust-lang.org/rustc/codegen-options/index.html)
- [mimalloc : l'allocateur et son mode sécurisé](https://github.com/microsoft/mimalloc)
- [GNU binutils : `readelf`](https://sourceware.org/binutils/docs/binutils/readelf.html)
- [axum : le framework HTTP du serveur](https://docs.rs/axum/latest/axum/)
- [tracing-subscriber : la syntaxe `EnvFilter` de `RUST_LOG`](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)
- [SQLite : la commande `sqlite3` et `.backup`](https://sqlite.org/cli.html)
- [SQLite : `PRAGMA integrity_check`](https://sqlite.org/pragma.html#pragma_integrity_check)
- [systemd : `systemd.service`](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html)
- [systemd : `systemd.exec`](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec.html)
- [systemd : `journalctl`](https://www.freedesktop.org/software/systemd/man/latest/journalctl.html)
- [nginx : le module proxy](https://nginx.org/en/docs/http/ngx_http_proxy_module.html)
- [nginx : `client_max_body_size`](https://nginx.org/en/docs/http/ngx_http_core_module.html#client_max_body_size)
- [nginx : `allow` et `deny`](https://nginx.org/en/docs/http/ngx_http_access_module.html)
- [curl : le manuel](https://curl.se/docs/manpage.html)
- [OSV.dev : l'API](https://google.github.io/osv.dev/api/)
- [NVD : l'API CVE 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [NIST FIPS 180-4 : la fonction de hachage SHA-256](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)
- [ASD-STE100 : Simplified Technical English](https://www.asd-ste100.org/)
