# Guide du développeur bomscan

Ce guide s'adresse aux personnes qui modifient le code source de bomscan. Il
décrit l'organisation du workspace, les conventions de code, les principes de
conception et chaque niveau de test de ce dépôt, avec les commandes exactes pour
les exécuter.

## Vue d'ensemble de l'architecture

bomscan est un workspace Rust composé de trois crates membres. Le fichier
`Cargo.toml` à la racine fixe la version commune (0.3.9), l'édition (2021), la
licence et toutes les versions de dépendances dans `[workspace.dependencies]`.
Les crates membres en héritent avec `workspace = true`.

| Crate            | Chemin                  | Type         | Responsabilité                                                                                                                                                                 |
| ---------------- | ----------------------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `bomscan-core`   | `crates/bomscan-core`   | bibliothèque | Analyseurs SBOM (SPDX JSON et tag-value, CycloneDX JSON et XML), recherche de vulnérabilités (OSV.dev, NVD, CISA KEV), contrôle des licences, rapports, base de données locale |
| `bomscan`        | `crates/bomscan-cli`    | binaire      | La ligne de commande `bomscan` : `scan`, `validate`, `db`, `init` et `version`                                                                                                 |
| `bomscan-server` | `crates/bomscan-server` | binaire      | L'API HTTP axum qui enregistre les rapports d'analyse par compte dans SQLite ; non publiée sur crates.io                                                                       |

### Frontières entre les crates

- `bomscan-core` contient toute la logique métier. Ses modules sont `parser`,
  `vuln` (`osv`, `nvd`, `kev`), `license`, `version`, `report` (tableau, JSON,
  SARIF, HTML, rapport EU CRA et badge), `db`, `models`, `errors` et `http`.
- `bomscan-core` a une seule fonctionnalité optionnelle, `cli` (active par
  défaut). Elle dérive seulement `clap::ValueEnum` pour le format de sortie des
  rapports. Les crates de fuzzing utilisent la bibliothèque avec
  `default-features = false`.
- `bomscan` (la CLI) analyse les arguments dans `src/cli.rs`, génère la
  structure du projet dans `src/init.rs` et appelle `bomscan-core` depuis
  `src/main.rs`. Elle ne contient aucune logique d'analyse ni de recherche.
- `bomscan-server` n'utilise de `bomscan-core` que le type
  `models::AnalysisReport`. Les routes sont dans `src/routes/` (`auth.rs`,
  `scans.rs`, `mod.rs`), le stockage dans `src/db.rs` et la traduction des
  erreurs dans `src/errors.rs`.
- Chaque requête HTTPS sortante passe par `bomscan-core/src/http.rs`.

Les cibles de fuzzing se trouvent dans trois workspaces Cargo distincts sous
`crates/bomscan-core/` : `fuzz/` (cargo-fuzz), `hfuzz/` (honggfuzz) et `afl/`
(AFL++). Chacun a son propre `Cargo.lock`, de sorte que les dépendances de
fuzzing n'entrent jamais dans le workspace principal.

### Documentation d'architecture complémentaire

La description complète de l'architecture, avec les vues de contexte, de blocs
de construction, d'exécution et de déploiement, se trouve dans la
[documentation arc42](arc42/en/).

## Principes de conception

Les principes suivants sont visibles dans le code. Les conserver lors de toute
modification.

- **Entrée bornée.** Les analyseurs rejettent un fichier SBOM de plus de 50 MiB
  avant de le lire, ainsi qu'un SBOM de plus de 100 000 composants. Le serveur
  limite la taille des pages des listes d'analyses.
- **Sortie assainie.** Chaque analyseur fait passer les noms de composants par
  `sanitize_component_name`, qui supprime les séquences de traversée de
  répertoires. Les corps de fuzzing vérifient cet invariant.
- **Un corps de fuzzing par analyseur.** `bomscan_core::parser::fuzz_drive`
  contient une fonction par analyseur. Les quatre moteurs de fuzzing et la suite
  proptest appellent la même fonction.
- **Confiance figée.** Les clients HTTP utilisent rustls avec le fournisseur
  `ring` et ne font confiance qu'aux certificats racines de Mozilla intégrés au
  binaire. Le magasin de certificats du système d'exploitation n'est pas
  utilisé.
- **Écritures par capacités.** Chaque fichier que bomscan écrit passe par un
  `cap_std::fs::Dir` de `bomscan_core::capfs`. Seule `capfs::open_ambient_dir`
  utilise l'autorité ambiante ; tout ce qui est en dessous reçoit un `&Dir`, de
  sorte qu'un chemin avec `..` ou un lien symbolique qui sort du répertoire est
  refusé. Écrire les nouveaux fichiers par `capfs`, pas par `std::fs`. SQLite
  ouvre toujours `vuln.db` par son chemin. Le test
  `crates/bomscan-core/tests/capfs_boundary.rs` échoue sur une nouvelle
  utilisation de `std::fs` sans commentaire `// allow-std-fs: <raison>`, sur une
  écriture avec l'autorité ambiante et sur `ambient_authority` hors de
  `capfs.rs` (skills/rust-path-security).
- **Binaires durcis.** Le profil de release utilise la LTO complète (« fat »),
  une seule unité de génération de code, `panic = "abort"` et
  `overflow-checks = true`. Les deux binaires utilisent mimalloc en mode
  sécurisé comme allocateur global. Les cibles Linux reçoivent PIE, Full RELRO
  et une pile non exécutable depuis `.cargo/config.toml`.
- **La preuve plutôt que la configuration.** Un drapeau de durcissement n'est
  considéré comme acquis qu'après vérification du binaire construit
  (`scripts/verify_elf_hardening.sh`).
- **Hors ligne par défaut.** `cargo test` n'accède pas au réseau. Les tests qui
  interrogent des services en ligne sont marqués `#[ignore]` et ne s'exécutent
  que sur demande.

## Conventions de code

### Formatage et analyse statique

Le dépôt n'a ni `rustfmt.toml` ni `clippy.toml`. Le style par défaut de rustfmt
et le jeu de lints par défaut de Clippy s'appliquent. La CI rejette tout
avertissement de Clippy.

Avant chaque commit, exécuter ces commandes à la racine du dépôt :

```bash
cargo fmt --check
```

```bash
cargo clippy -- -D warnings
```

### Configuration des lints

Le `Cargo.toml` racine n'a pas de table `[workspace.lints]`. Le seul réglage de
lint se trouve dans `crates/bomscan-core/Cargo.toml` : il déclare `cfg(kani)`
comme configuration attendue, afin que les harnais de preuve Kani ne déclenchent
pas l'avertissement `unexpected_cfgs`.

### Style de code

`CONTRIBUTING.md` fixe ces règles :

- Suivre les conventions Rust habituelles ; `cargo fmt` impose le formatage.
- Garder les fonctions ciblées et courtes.
- Préférer une gestion explicite des erreurs à `.unwrap()`.
- Documenter les API publiques par des commentaires de documentation.

### Hook de pré-commit

Le dépôt fournit un hook Git de pré-commit dans `.githooks/pre-commit`. Dans une
première phase, il corrige ce qui peut l'être : `cargo fmt --all`,
`cargo clippy --fix`, `cargo update --workspace` et, s'il est installé,
`lineguard --fix`. Dans une seconde phase, il interrompt le commit au premier
échec de ces contrôles : typos, lineguard, lintscout, `cargo fmt --all --check`,
`cargo check`, `cargo clippy` avec `-D warnings`, `cargo test --all-targets`,
`cargo test --doc` et `cargo doc --no-deps`. `.githooks/hooks.env` définit
`RUST_LINTSCOUT_PATH=crates`.

Pour activer le hook dans son clone :

1. Installer les composants rustfmt et Clippy.

   ```bash
   rustup component add rustfmt clippy
   ```

2. Faire pointer Git vers le répertoire de hooks versionné.

   ```bash
   git config core.hooksPath .githooks
   ```

3. Facultatif : installer `typos`, `lineguard` et `lintscout`. Le hook ignore
   `lineguard` et `lintscout` s'ils ne sont pas installés.

Pour ignorer le hook lors d'un commit, définir `SKIP_RUST_HOOKS=1`. L'en-tête de
`.githooks/pre-commit` liste tous les autres réglages.

### Audit des dépendances

`deny.toml` configure les contrôles `advisories` et `bans` de `cargo deny`.
Aucune tâche de CI ne les exécute ; les exécuter avant une version :

```bash
cargo deny check advisories bans
```

## Niveaux de test

| Niveau                           | Outil                     | Emplacement                                   | Exécuté en CI                         |
| -------------------------------- | ------------------------- | --------------------------------------------- | ------------------------------------- |
| Tests unitaires et d'intégration | `cargo test`              | toutes les crates                             | `ci.yml`, chaque push et PR           |
| Tests fondés sur les propriétés  | proptest                  | `crates/bomscan-core/tests/`                  | `ci.yml` ; passe longue chaque nuit   |
| Tests à réponse connue en ligne  | `cargo test -- --ignored` | `crates/bomscan-cli/tests/`                   | non                                   |
| Fuzzing (libFuzzer)              | cargo-fuzz                | `crates/bomscan-core/fuzz/`                   | `deep-testing.yml`, chaque nuit       |
| Fuzzing (honggfuzz)              | cargo-hongg               | `crates/bomscan-core/hfuzz/`                  | `deep-testing.yml`, compilation seule |
| Fuzzing (AFL++)                  | cargo-afl                 | `crates/bomscan-core/afl/`                    | `deep-testing.yml`, compilation seule |
| Fuzzing (test-fuzz)              | cargo-test-fuzz 8.1.1     | `parser::fuzz_drive::tf_*`                    | `deep-testing.yml`, 60 s par cible    |
| Vérification de modèles          | Kani 0.68.0               | `version.rs`, module `proofs`                 | `deep-testing.yml`, chaque nuit       |
| Comportement indéfini            | Miri                      | modules purs de `bomscan-core`                | `deep-testing.yml`, chaque nuit       |
| Tests de mutation                | cargo-mutants             | `bomscan-core`                                | `deep-testing.yml`, seuil de 90 %     |
| Bancs d'essai                    | criterion                 | `crates/bomscan-core/benches/sbom.rs`         | non                                   |
| Contrat de l'API HTTP            | Bruno                     | `test/bruno/`                                 | `ci.yml`                              |
| Rendu des rapports et a11y       | Playwright avec axe-core  | `test/playwright/`                            | `ci.yml`                              |
| Scripts shell                    | bash -n, ShellCheck, bats | `scripts/`, `test/bruno/`, `test/playwright/` | `ci.yml`                              |
| Durcissement des binaires        | `verify_elf_hardening.sh` | `scripts/`                                    | `ci.yml` et `release.yml`             |

`deep-testing.yml` s'exécute chaque nuit à 02:17 UTC et sur déclenchement
manuel.

[Les séquences de test](Test_Sequences.fr.md) donnent pour chaque couche les
commandes exécutables, le critère de réussite et l'inventaire actuel.

## Exécuter les tests unitaires, d'intégration et de propriétés

1. Exécuter tous les tests de toutes les cibles du workspace.

   ```bash
   cargo test --workspace --all-targets
   ```

2. Exécuter les tests de documentation.

   ```bash
   cargo test --workspace --doc
   ```

Les suites proptest exécutent 512 ou 1 024 cas lors d'une exécution normale.
Pour la passe longue de la tâche nocturne, définir `PROPTEST_CASES` :

```bash
PROPTEST_CASES=4096 cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
```

### Tests du code qui utilise le réseau ou `$HOME`

Les tests unitaires s'exécutent hors ligne. Trois conventions permettent de
tester sans réseau le code qui interroge OSV.dev, NVD, CISA KEV ou la base
locale :

- Chaque client a une fonction privée qui reçoit l'adresse en paramètre :
  `osv::query_batch_at`, `nvd::query_batch_at` (aussi les en-têtes de requête et
  le délai entre les requêtes) et `kev::fetch_kev_lookup_at`. La fonction
  publique ne fait que passer l'adresse réelle. Les tests appellent la fonction
  `*_at`.
- `vuln::test_http` (compilations de test uniquement) fournit `serve`, qui
  répond par une réponse HTTP préparée à chaque connexion sur `127.0.0.1` puis
  cesse d'écouter, `response`, qui construit une telle réponse, et `block_on`.
  Un test de pagination, de nouvelle tentative ou d'échec donne à `serve` la
  suite de réponses dont il a besoin. Une adresse où rien n'écoute produit une
  erreur de connexion.
- Les fonctions de la base qui lisent `$HOME` (`default_db_path`, `import`,
  `export`, `info`, `staleness_days`, `lookup_offline`) sont testées dans
  `crates/bomscan-core/tests/db_home.rs`. `$HOME` est partagé par tout le
  processus, ce fichier ne contient donc qu'un seul test ; ne pas y en ajouter
  un second.

Les générateurs de rapports écrivent dans un `std::io::Write`.
`report::write_report` reçoit la sortie et le flux d'erreur, un test produit
donc un rapport dans deux tampons. `render_with_product` passe stdout et stderr.
Le forçage de `colored` est global ; un test qui le modifie prend le verrou
`COLOUR` de `report::tests`.

### Tests à réponse connue en ligne

Les tests à réponse connue de `crates/bomscan-cli/tests/known_answer_live.rs`
analysent de petits SBOM auprès des services en ligne OSV.dev, NVD et CISA KEV.
Ils vérifient que des CVE précises sont signalées ou non.

**NOTICE :** Ces tests envoient les noms et versions des composants des SBOM de
test à des services externes. Ne les exécuter que sur un hôte autorisé à joindre
ces services.

```bash
cargo test -p bomscan --test known_answer_live -- --ignored --test-threads=1
```

## Exécuter les moteurs de fuzzing

Les quatre moteurs testent les mêmes quatre cibles d'analyseur :
`cyclonedx_json`, `cyclonedx_xml`, `spdx_json` et `spdx_tag_value`. Le corpus
initial se trouve dans `crates/bomscan-core/fuzz/corpus/fuzz_<target>/`. Les
tâches de CI des moteurs de fuzzing utilisent la chaîne d'outils nightly.

### cargo-fuzz (libFuzzer)

1. Installer cargo-fuzz.

   ```bash
   cargo install cargo-fuzz --locked
   ```

2. Aller dans la crate principale.

   ```bash
   cd crates/bomscan-core
   ```

3. Tester une cible pendant une durée fixe. Cet exemple dure 60 secondes.

   ```bash
   cargo +nightly fuzz run fuzz_cyclonedx_json -- -max_total_time=60
   ```

Un plantage est écrit dans `crates/bomscan-core/fuzz/artifacts/`. La tâche
nocturne teste chaque cible pendant 15 minutes.

### honggfuzz

1. Installer les bibliothèques système (noms de paquets Debian et Ubuntu).

   ```bash
   sudo apt-get install -y binutils-dev libunwind-dev
   ```

2. Installer cargo-hongg.

   ```bash
   cargo install cargo-hongg --locked
   ```

3. Aller dans le workspace honggfuzz.

   ```bash
   cd crates/bomscan-core/hfuzz
   ```

4. Tester une cible.

   ```bash
   cargo hongg run hfuzz_cyclonedx_json
   ```

### AFL++

1. Installer cargo-afl.

   ```bash
   cargo install cargo-afl --version 0.18.2 --locked
   ```

2. Aller dans le workspace AFL++.

   ```bash
   cd crates/bomscan-core/afl
   ```

3. Compiler AFL++ et les cibles. `--force` recompile l'environnement d'exécution
   LLVM d'AFL++ s'il a été compilé pour une autre nightly de Rust ; sans cette
   option, `cargo afl config` s'arrête avec « AFL LLVM runtime was already
   built ».

   ```bash
   cargo afl config --build --force && cargo afl build
   ```

4. Tester une cible à partir du corpus initial commun.

   ```bash
   cargo afl fuzz -i ../fuzz/corpus/fuzz_spdx_json -o out target/debug/afl_spdx_json
   ```

### test-fuzz

Les enveloppes test-fuzz sont `tf_cyclonedx_json`, `tf_cyclonedx_xml`,
`tf_spdx_json` et `tf_spdx_tag_value` dans `parser::fuzz_drive`. Le
`cargo-test-fuzz` installé doit avoir la même version que la dépendance de
développement `test-fuzz` (8.1.1).

1. Installer cargo-test-fuzz.

   ```bash
   cargo install cargo-test-fuzz --version 8.1.1 --locked
   ```

2. Capturer le corpus à partir des fichiers initiaux.

   ```bash
   cargo test -p bomscan-core --lib parser::tests::test_fuzz_wrappers
   ```

3. Tester une enveloppe pendant 60 secondes. cargo-test-fuzz 8 reçoit la cible
   comme dernier argument, par son chemin complet ; il n'a pas d'option
   `--target`. `cargo test-fuzz -p bomscan-core --list` affiche les noms.
   `--exit-code` désactive l'écran d'AFL++ et termine avec le code 0 quand la
   limite de temps est atteinte.

   ```bash
   cargo test-fuzz -p bomscan-core --exact --exit-code --max-total-time 60 parser::fuzz_drive::tf_spdx_json
   ```

## Exécuter les vérifications formelles et dynamiques

### Preuves Kani

Les harnais de preuve se trouvent dans le module `proofs` de
`crates/bomscan-core/src/version.rs`. Ils ne sont compilés que sous `cfg(kani)`.

1. Installer Kani dans la version figée.

   ```bash
   cargo install --locked kani-verifier --version 0.68.0
   ```

2. Configurer Kani.

   ```bash
   cargo kani setup
   ```

3. Aller dans la crate principale.

   ```bash
   cd crates/bomscan-core
   ```

4. Exécuter toutes les preuves.

   ```bash
   cargo kani
   ```

### Miri

Miri exécute les modules purs `version`, `license` et `parser`. Le code SQLite
et réseau ne peut pas s'exécuter sous Miri. Les tests qui lisent de très grandes
entrées sont marqués `#[cfg_attr(miri, ignore)]`.

1. Installer le composant Miri pour la chaîne d'outils nightly.

   ```bash
   rustup +nightly component add miri
   ```

2. Exécuter les tests sous Miri.

   ```bash
   MIRIFLAGS=-Zmiri-disable-isolation PROPTEST_CASES=16 cargo +nightly miri test -p bomscan-core --lib -- version:: license:: parser:: --skip auto_generate --skip test_fuzz_wrappers
   ```

### cargo-mutants

La configuration se trouve dans `.cargo/mutants.toml`. Elle utilise le profil
Cargo `mutants` du `Cargo.toml` racine et exécute les tests avec cargo-nextest.
Les tests, les bancs d'essai, les enveloppes de fuzzing et les preuves Kani sont
exclus. La tâche nocturne échoue si le score de mutation de `bomscan-core` est
inférieur à 90 %.

1. Installer cargo-mutants et cargo-nextest.

   ```bash
   cargo install cargo-mutants cargo-nextest --locked
   ```

2. Exécuter les mutants de la crate principale.

   ```bash
   cargo mutants -p bomscan-core -j 4 --no-shuffle
   ```

Les résultats se trouvent dans `mutants.out/`. Le fichier
`mutants.out/outcomes.json` contient le nombre de mutants détectés, manqués,
expirés et non viables.

La tâche nocturne calcule le score ainsi : détectés / (détectés + manqués +
expirés). Les mutants non viables ne comptent pas. Une exécution complète dure
environ une heure sur le runner de CI. Pour contrôler un seul fichier en local,
donner son chemin et laisser cargo-mutants n'exécuter que les tests de la
bibliothèque :

```bash
cargo mutants -p bomscan-core --file crates/bomscan-core/src/vuln/nvd.rs -j 2 -- --lib
```

`mutants.out/missed.txt` liste les mutants qu'aucun test n'a détectés. Un test
manque quand un mutant manqué change ce qu'un utilisateur peut observer.
Quelques mutants ne peuvent pas changer le comportement, par exemple `|`
remplacé par `^` sur des bits qui ne se chevauchent jamais ; les laisser.

## Exécuter les bancs d'essai

Les bancs d'essai criterion de `crates/bomscan-core/benches/sbom.rs` mesurent
les chemins critiques d'une analyse avec 10, 100, 1 000 et 10 000 composants.
Ils servent à comparer une modification à une référence enregistrée, sur une
machine au repos. Ils ne doivent pas servir de condition de fusion.

1. Enregistrer une référence avant la modification.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --save-baseline before
   ```

2. Effectuer la modification.

3. Comparer avec la référence.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --baseline before
   ```

## Exécuter les suites de bout en bout

### Tests de l'API avec Bruno

La collection Bruno de `test/bruno/collections/` vérifie le contrat HTTP de
`bomscan-server` dans trois dossiers : `auth`, `health` et `scans`. Le script
`test/bruno/run.sh` ne démarre pas le serveur. Il nécessite `node` et `npm` et
exécute la CLI Bruno figée (`@usebruno/cli@3.2.2`) via `npm`. Toutes les options
figurent dans la [référence du script](../test/bruno/run.README.md).

Le serveur crée `bomscan-server.db` dans son répertoire de travail et écoute sur
le port 3000. Le démarrer dans un répertoire temporaire, afin que la base de
test ne pollue pas le clone.

1. Compiler le serveur.

   ```bash
   cargo build --locked -p bomscan-server
   ```

2. Mémoriser le chemin du dépôt.

   ```bash
   repo="$(pwd)"
   ```

3. Aller dans un nouveau répertoire temporaire.

   ```bash
   cd "$(mktemp -d)"
   ```

4. Démarrer le serveur en arrière-plan.

   ```bash
   "${repo}/target/debug/bomscan-server" &
   ```

5. Revenir dans le dépôt.

   ```bash
   cd "${repo}"
   ```

6. Vérifier que le serveur répond. La sortie attendue est `ok`.

   ```bash
   curl --silent --fail http://127.0.0.1:3000/health
   ```

7. Exécuter la collection avec l'environnement `development`.

   ```bash
   bash test/bruno/run.sh development
   ```

8. Arrêter le serveur.

   ```bash
   kill %1
   ```

Le code de sortie 0 signifie que chaque dossier a réussi et a exécuté toutes ses
requêtes. Les rapports JUnit et JSON se trouvent dans `test/bruno/results/`,
sauf si `BRUNO_RESULTS_DIR` désigne un autre répertoire.

### Tests des rapports avec Playwright

La suite Playwright vérifie le rapport HTML et le rapport EU CRA dans Chromium,
Firefox et WebKit : rendu, injection de script, absence de requêtes externes et
WCAG 2.2 AA avec axe-core. Le script `test/playwright/run.sh` construit une base
de vulnérabilités de test à partir de `test/fixtures/vuln-db.sql`, produit
quatre rapports hors ligne, les sert en HTTPS avec un certificat de
développement local et exécute la suite. Il nécessite `node`, `sqlite3`,
`openssl` et `curl`. Toutes les options figurent dans la
[référence du script](../test/playwright/run.README.md).

1. Compiler la CLI.

   ```bash
   cargo build --locked -p bomscan
   ```

2. Aller dans le répertoire de la suite.

   ```bash
   cd test/playwright
   ```

3. Installer les paquets npm figés.

   ```bash
   npm ci
   ```

4. Installer les trois navigateurs.

   ```bash
   npm run install:browser
   ```

5. Vérifier les types de la suite.

   ```bash
   npm run typecheck
   ```

6. Revenir à la racine du dépôt.

   ```bash
   cd ../..
   ```

7. Produire les rapports et exécuter la suite.

   ```bash
   bash test/playwright/run.sh
   ```

Le code de sortie 0 signifie que chaque test a réussi. Pour afficher le rapport
HTML de la dernière exécution, lancer `npm run report` dans `test/playwright`.

## Exécuter les contrôles shell et de durcissement

### Scripts shell et tests bats associés

Chaque script Bash a un fichier de tests `.bats` et un fichier `.README.md`
associés. Les fichiers bats nécessitent bats 1.5.0 ou une version ultérieure.

1. Vérifier la syntaxe des scripts.

   ```bash
   bash -n scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

2. Exécuter ShellCheck avec tous les contrôles optionnels.

   ```bash
   shellcheck -o all scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

3. Exécuter les tests bats.

   ```bash
   bats scripts/verify_elf_hardening.bats test/bruno/run.bats test/playwright/run.bats
   ```

### Contrôle du durcissement ELF

`scripts/verify_elf_hardening.sh` lit les exécutables ELF Linux avec `readelf`
et vérifie quatre propriétés : PIE, RELRO, Full RELRO et une pile non
exécutable. Il nécessite GNU binutils et s'exécute sous Linux. Les détails
figurent dans la
[référence du script](../scripts/verify_elf_hardening.README.md).

1. Compiler les binaires de release pour la cible Linux.

   ```bash
   cargo build --release --locked --target x86_64-unknown-linux-gnu -p bomscan -p bomscan-server
   ```

2. Vérifier les deux binaires.

   ```bash
   bash scripts/verify_elf_hardening.sh target/x86_64-unknown-linux-gnu/release/bomscan target/x86_64-unknown-linux-gnu/release/bomscan-server
   ```

Le code de sortie 0 signifie que chaque binaire a réussi les quatre contrôles.
Le code de sortie 1 signifie qu'au moins un contrôle a échoué. Le workflow de
release exécute le même contrôle sur chaque binaire Linux avant de l'empaqueter.

## Avis de sécurité

Les avis de sécurité sont des documents CSAF 2.1 situés dans
`csaf/<year>/<number>/bomscan-sa-<year>-<number>.json`. Chaque avis est
accompagné de cinq fichiers de sommes de contrôle, avec les suffixes `.sha-256`,
`.sha-512`, `.sha3-512`, `.shake256-512` et `.blake3-512`. Ce dépôt ne contient
aucun script qui génère les avis ou les sommes de contrôle. Signaler les
vulnérabilités comme décrit dans la [politique de sécurité](../SECURITY.md).

## Processus de contribution

Le [guide de contribution](../CONTRIBUTING.md) fait foi. En résumé :

1. Ouvrir d'abord un ticket pour toute modification non triviale.
2. Créer un fork du dépôt et une branche de fonctionnalité à partir de `master`.
3. Écrire des tests pour tout nouveau comportement. Pour une correction de
   bogue, ajouter un test de non-régression.
4. Exécuter `cargo fmt`, `cargo clippy -- -D warnings` et `cargo test`.
5. Ouvrir une pull request qui explique ce qui a changé et pourquoi.

La CI (`.github/workflows/ci.yml`) exécute à chaque pull request les tâches de
formatage, Clippy, tests, durcissement ELF, shell, Bruno et Playwright. Une pull
request doit toutes les réussir. Le [journal des modifications](../CHANGELOG.md)
liste les modifications par version.

## Documents associés

- [README du dépôt](../README.md)
- [Guide de contribution](../CONTRIBUTING.md)
- [Politique de sécurité](../SECURITY.md)
- [Journal des modifications](../CHANGELOG.md)
- [Exemples de SBOM](../examples/README.md)
- [Documentation d'architecture arc42](arc42/en/)

## Références

Spécifications :

- [Spécification SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/)
- [Vue d'ensemble de la spécification CycloneDX](https://cyclonedx.org/specification/overview/)
- [Documentation de l'API OSV.dev](https://google.github.io/osv.dev/api/)
- [API NVD Vulnerability 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Catalogue CISA des Known Exploited Vulnerabilities](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/)
- [Spécification OASIS CSAF 2.1](https://docs.oasis-open.org/csaf/csaf/v2.1/)
- [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/)
- [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Outils et bibliothèques :

- [Le livre Cargo](https://doc.rust-lang.org/cargo/)
- [Documentation de rustfmt](https://rust-lang.github.io/rustfmt/)
- [Documentation de Clippy](https://doc.rust-lang.org/clippy/)
- [Documentation de Git (`core.hooksPath`)](https://git-scm.com/doc)
- [Correcteur orthographique typos](https://github.com/crate-ci/typos)
- [axum : le framework HTTP du serveur](https://docs.rs/axum/latest/axum/)
- [rustls : la bibliothèque TLS des clients HTTP](https://docs.rs/rustls/latest/rustls/)
- [mimalloc : l'allocateur et son mode sécurisé](https://github.com/microsoft/mimalloc)
- [Le livre proptest](https://proptest-rs.github.io/proptest/)
- [Rust Fuzz Book : cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)
- [honggfuzz](https://github.com/google/honggfuzz)
- [cargo-hongg (crate `hongg`)](https://docs.rs/hongg)
- [Documentation d'AFL++](https://aflplus.plus/docs/)
- [Rust Fuzz Book : afl.rs](https://rust-fuzz.github.io/book/afl.html)
- [test-fuzz](https://github.com/trailofbits/test-fuzz)
- [Documentation de Kani Rust Verifier](https://model-checking.github.io/kani/)
- [Miri](https://github.com/rust-lang/miri)
- [Documentation de cargo-mutants](https://mutants.rs/)
- [cargo-nextest](https://nexte.st/)
- [Guide de l'utilisateur de Criterion.rs](https://bheisler.github.io/criterion.rs/book/)
- [Documentation de la CLI Bruno](https://docs.usebruno.com/bru-cli/overview)
- [Documentation de Playwright Test](https://playwright.dev/docs/intro)
- [axe-core pour Playwright](https://playwright.dev/docs/accessibility-testing)
- [Documentation de bats-core](https://bats-core.readthedocs.io/)
- [ShellCheck](https://www.shellcheck.net/)
- [GNU binutils : `readelf`](https://sourceware.org/binutils/docs/binutils/readelf.html)
- [Manuel de curl](https://curl.se/docs/manpage.html)

Documents associés dans ce dépôt :

- [Séquences de test](Test_Sequences.fr.md)
- [Référence de bomscan : commandes, options et API HTTP](../REFERENCE.md)
- [Guide de l'utilisateur](User_Guide.fr.md)
- [Guide de l'administrateur](Administrator_Guide.fr.md)
- [Guide de contribution](../CONTRIBUTING.md)
- [Documentation d'architecture arc42](arc42/en/)
