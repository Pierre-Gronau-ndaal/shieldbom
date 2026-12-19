# Séquences de test de bomscan

Ce document est la source de référence, tenue à la main, des séquences de test
exécutables de l'espace de travail bomscan. Chaque section numérotée décrit une
couche de test. Elle donne l'objectif, les prérequis et les commandes. Elle
donne aussi le critère de réussite, la tâche de CI et l'inventaire actuel. La
section §13 liste ce que la Definition of done de ndaal exige et ce qui manque
encore à ce dépôt.

Exécuter toutes les commandes depuis la racine du dépôt, sauf si une étape
indique un autre répertoire. Mettre à jour ce document dans la même modification
qui ajoute, supprime ou renomme un test, une cible de fuzzing, une preuve ou une
suite.

## Vue d'ensemble

Les couches forment une pyramide. Les couches rapides du bas s'exécutent à
chaque pull request. Les couches lentes et profondes du haut s'exécutent chaque
nuit ou à la main.

| §   | Couche                              | Outil                     | Inventaire                        | Exécution en CI                     |
| --- | ----------------------------------- | ------------------------- | --------------------------------- | ----------------------------------- |
| §1  | Unitaires et d'intégration          | `cargo test`              | 604 tests                         | `ci.yml`, tâche `test`              |
| §2  | Basés sur les propriétés            | proptest                  | 26 propriétés dans 3 fichiers     | `ci.yml` ; passe `deep-testing.yml` |
| §3  | Known-answer en direct              | `cargo test -- --ignored` | 4 tests                           | non                                 |
| §4  | Bancs d'essai                       | criterion                 | 3 groupes dans 1 fichier          | non                                 |
| §5  | Fuzzing                             | 4 moteurs                 | 4 cibles par moteur               | `deep-testing.yml`                  |
| §6  | Vérification de modèle              | Kani 0.68.0               | 4 preuves                         | `deep-testing.yml`, tâche `kani`    |
| §7  | Comportement indéfini               | Miri                      | 3 modules purs                    | `deep-testing.yml`, tâche `miri`    |
| §8  | Tests de mutation                   | cargo-mutants             | `bomscan-core`, seuil 90 %        | `deep-testing.yml`, tâche `mutants` |
| §9  | Contrat de l'API HTTP               | Bruno                     | 32 requêtes, 100 assertions       | `ci.yml`, tâche `bruno`             |
| §10 | Rendu des rapports et accessibilité | Playwright avec axe-core  | 30 tests dans 3 navigateurs       | `ci.yml`, tâche `playwright`        |
| §11 | Scripts shell                       | bash -n, ShellCheck, bats | 3 scripts, 183 tests bats         | `ci.yml`, tâche `shell`             |
| §12 | Durcissement des binaires           | `verify_elf_hardening.sh` | 2 cibles, 4 contrôles par binaire | `ci.yml`, tâche `elf-hardening`     |

`ci.yml` s'exécute à chaque push sur `master` et à chaque pull request.
`deep-testing.yml` s'exécute chaque nuit à 02:17 UTC et sur déclenchement
manuel.

## §1 Tests unitaires et d'intégration

### Objectif

Les tests unitaires contrôlent les fonctions des trois crates. Ils couvrent
l'analyse des SBOM, la comparaison des versions et des plages, et les clients
OSV.dev, NVD et CISA KEV. Ils couvrent aussi les contrôles de licence, les
générateurs de rapports, la CLI et le serveur HTTP. Ils s'exécutent hors ligne.

### Prérequis

- La chaîne d'outils Rust stable.

### Séquence

1. Exécuter tous les tests de toutes les cibles de l'espace de travail.

   ```bash
   cargo test --workspace --all-targets
   ```

2. Exécuter les tests de documentation. La passe `--all-targets` ne les inclut
   pas, cette passe est donc obligatoire.

   ```bash
   cargo test --workspace --doc
   ```

### Critère de réussite

Les deux commandes se terminent avec le code 0. Chaque ligne `test result:`
affiche `0 failed`. Le nombre de tests ignorés est 6 : les 4 tests en direct de
la §3 et les 2 tests en direct de la mise à jour automatique dans
`crates/bomscan-cli/tests/updater_live.rs`.

### CI

`ci.yml`, tâche `test`, exécute les deux commandes à chaque pull request.

### Inventaire

| Crate            | Emplacement                                                                                                       | Tests |
| ---------------- | ----------------------------------------------------------------------------------------------------------------- | ----- |
| `bomscan-core`   | modules de `src/`                                                                                                 | 445   |
| `bomscan-core`   | `tests/capfs_boundary.rs`, `tests/db_home.rs`, `tests/test_path_security.rs`                                      | 64    |
| `bomscan` (CLI)  | `src/` (bibliothèque et binaire)                                                                                  | 45    |
| `bomscan` (CLI)  | `tests/capfs_cli.rs`, `offline_db_cli.rs`, `self_update_is_mandatory.rs`, `update_cli.rs`, `updater_transport.rs` | 42    |
| `bomscan-server` | `src/`                                                                                                            | 8     |

Les 445 tests des modules de `bomscan-core` incluent 8 tests que l'attribut
`test_fuzz` génère pour les 4 enveloppes test-fuzz de la §5.4. Les tests des
clients OSV.dev, NVD et CISA KEV reçoivent leurs réponses d'un serveur HTTP
local (`vuln::test_http`), ils s'exécutent donc aussi hors ligne. Les 26
propriétés proptest de la §2 et les tests en direct ignorés de la §3 ne sont pas
dans ce tableau.

L'espace de travail n'a pas encore de tests de documentation. La passe `--doc`
s'exécute et signale 0 test. Garder cette passe, pour qu'un nouvel exemple de
documentation soit testé.

## §2 Tests basés sur les propriétés

### Objectif

Les suites proptest encodent des invariants, pas des exemples isolés. Elles
génèrent des entrées, contrôlent chaque invariant et réduisent un échec à une
entrée minimale. La suite des analyseurs appelle les mêmes corps
`parser::fuzz_drive` que les quatre moteurs de fuzzing de la §5. Ainsi, la porte
rapide `cargo test` couvre aussi le contrat de fuzzing.

### Prérequis

- La chaîne d'outils Rust stable.

### Séquence

1. Exécuter les trois suites avec leur nombre de cas par défaut.

   ```bash
   cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
   ```

2. Facultatif : exécuter la longue passe de la tâche nocturne.

   ```bash
   PROPTEST_CASES=4096 cargo test -p bomscan-core --test proptest_version --test proptest_license --test proptest_parser
   ```

### Critère de réussite

La commande se termine avec le code 0 et affiche `0 failed` pour chaque suite.
Quand une propriété échoue, proptest écrit l'entrée réduite dans un fichier
`*.proptest-regressions` à côté de la suite. Committer ce fichier avec la
correction. Les exécutions suivantes rejouent d'abord l'entrée enregistrée.

### CI

- `ci.yml`, tâche `test`, exécute les suites avec leur nombre de cas par défaut.
- `deep-testing.yml`, tâche `proptest-long`, les exécute avec
  `PROPTEST_CASES=4096`.

### Inventaire

Toutes les suites se trouvent dans `crates/bomscan-core/tests/`.

| Fichier               | Propriétés | Cas par défaut | Invariants                                                                                                                                                                                                                      |
| --------------------- | ---------- | -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `proptest_version.rs` | 14         | 1 024          | l'analyse des versions ne panique jamais ; l'affichage fait l'aller-retour ; l'ordre concorde avec l'égalité, est antisymétrique et transitif ; bornes des plages ; correspondance des fournisseurs ; CPE 2.2 et 2.3 concordent |
| `proptest_license.rs` | 4          | 1 024          | chaque problème est comptabilisé ; une licence manquante est signalée une fois ; les licences permissives et personnalisées ne déclenchent rien ; le copyleft est trouvé dans les expressions SPDX                              |
| `proptest_parser.rs`  | 8          | 512            | les quatre analyseurs sont totaux sur des octets arbitraires ; les noms de composants avec traversée de chemin ne passent aucun des quatre analyseurs                                                                           |

`proptest_version.proptest-regressions` contient deux cas d'échec enregistrés.

## §3 Tests known-answer en direct

### Objectif

Les tests known-answer analysent de petits SBOM avec les services en direct
OSV.dev, NVD et CISA KEV. Ils contrôlent que des CVE précises sont signalées ou
ne le sont pas. Ils ne contrôlent pas les totaux, car NVD change chaque jour.
Ces tests trouvent des lacunes que les tests unitaires hors ligne ne trouvent
pas, par exemple un format de version que la comparaison ne traite pas.

**NOTICE :** Ces tests envoient les noms et versions des composants des SBOM de
test à OSV.dev, NVD et CISA KEV. Une politique d'hôte peut interdire ce trafic.
N'exécuter ces tests que sur un hôte autorisé à joindre ces services.

### Prérequis

- La chaîne d'outils Rust stable.
- Un accès réseau à OSV.dev, NVD et CISA KEV.
- Facultatif : une clé d'API NVD dans `BOMSCAN_NVD_API_KEY`. Sans clé, NVD
  autorise peu de requêtes, et une analyse peut s'arrêter sur une limite de
  débit.

### Séquence

1. Facultatif : définir sa clé d'API NVD.

   ```bash
   export BOMSCAN_NVD_API_KEY='<your-nvd-api-key>'
   ```

2. Exécuter les tests ignorés l'un après l'autre.

   ```bash
   cargo test -p bomscan --test known_answer_live -- --ignored --test-threads=1
   ```

### Critère de réussite

La commande se termine avec le code 0 et affiche `4 passed`. Une analyse
incomplète (code de sortie 2 de `bomscan`) fait échouer le test. Le plus
souvent, la cause est la limite de débit de NVD : définir `BOMSCAN_NVD_API_KEY`
et exécuter les tests à nouveau.

### CI

Aucun workflow n'exécute ces tests. Ils sont `#[ignore]` par défaut.

### Inventaire

`crates/bomscan-cli/tests/known_answer_live.rs` contient 4 tests. Les fixtures
se trouvent dans `crates/bomscan-cli/tests/fixtures/known-answer/`.

| Test                                   | Fixture                           |
| -------------------------------------- | --------------------------------- |
| `openssl_3_0_8_generic`                | `openssl-3.0.8-generic.cdx.json`  |
| `openssl_1_1_1k_conan`                 | `openssl-1.1.1k-conan.cdx.json`   |
| `openssl_1_0_1f_generic_heartbleed`    | `openssl-1.0.1f-generic.cdx.json` |
| `openssl_1_0_1g_generic_no_heartbleed` | `openssl-1.0.1g-generic.cdx.json` |

## §4 Bancs d'essai

### Objectif

Les bancs d'essai criterion mesurent les chemins critiques d'une analyse. Ils
servent à savoir si une optimisation fonctionne, sur une machine calme, par
rapport à une référence enregistrée. Ne pas les utiliser comme porte de fusion :
un exécuteur de CI partagé est trop bruyant pour des comparaisons de temps réel.

### Prérequis

- La chaîne d'outils Rust stable.
- Une machine calme. Ne pas exécuter d'autres tâches lourdes pendant la mesure.

### Séquence

1. Enregistrer une référence avant la modification.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --save-baseline before
   ```

2. Effectuer la modification.

3. Comparer avec la référence.

   ```bash
   cargo bench -p bomscan-core --bench sbom -- --baseline before
   ```

### Critère de réussite

Il n'y a pas de critère de réussite automatique. Lire l'évolution que criterion
signale pour chaque banc d'essai. Une régression hors du seuil de bruit doit
être justifiée avant la fusion.

### CI

Aucun workflow n'exécute les bancs d'essai.

### Inventaire

`crates/bomscan-core/benches/sbom.rs` construit ses entrées à partir des SBOM
d'exemple de `examples/`, avec 10, 100, 1 000 et 10 000 composants.

| Groupe          | Bancs d'essai                                           |
| --------------- | ------------------------------------------------------- |
| `parse_sbom`    | `cyclonedx_json` et `spdx_json`, un par taille d'entrée |
| `version`       | `semver_parse`, `range_contains`                        |
| `license_check` | un par taille d'entrée                                  |

## §5 Fuzzing

### Objectif

Les quatre analyseurs de SBOM lisent des entrées non fiables. Quatre moteurs de
fuzzing cherchent des entrées qui font paniquer ou bloquer un analyseur, ou qui
lui font accepter une sortie dangereuse. Chaque moteur appelle les mêmes corps
dans `parser::fuzz_drive`. Chaque corps ignore les octets qui ne sont pas de
l'UTF-8 et analyse le texte. Il panique volontairement quand un SBOM analysé
viole un invariant, par exemple un nom de composant avec traversée de chemin.
Ainsi, un fuzzer signale une sortie dangereuse comme un plantage.

### Inventaire

| Moteur          | Emplacement                  | Cibles                                                                                   |
| --------------- | ---------------------------- | ---------------------------------------------------------------------------------------- |
| cargo-fuzz      | `crates/bomscan-core/fuzz/`  | `fuzz_cyclonedx_json`, `fuzz_cyclonedx_xml`, `fuzz_spdx_json`, `fuzz_spdx_tag_value`     |
| honggfuzz       | `crates/bomscan-core/hfuzz/` | `hfuzz_cyclonedx_json`, `hfuzz_cyclonedx_xml`, `hfuzz_spdx_json`, `hfuzz_spdx_tag_value` |
| AFL++           | `crates/bomscan-core/afl/`   | `afl_cyclonedx_json`, `afl_cyclonedx_xml`, `afl_spdx_json`, `afl_spdx_tag_value`         |
| test-fuzz 8.1.1 | `parser::fuzz_drive`         | `tf_cyclonedx_json`, `tf_cyclonedx_xml`, `tf_spdx_json`, `tf_spdx_tag_value`             |

Le corpus initial se trouve dans
`crates/bomscan-core/fuzz/corpus/fuzz_<target>/`. Il compte 10 fichiers : 6 pour
`cyclonedx_json`, 2 pour `spdx_json` et 1 pour chacun de `cyclonedx_xml` et
`spdx_tag_value`. Les espaces de travail honggfuzz et AFL++ ont leurs propres
`Cargo.toml` et `Cargo.lock`.

### Prérequis

- La chaîne d'outils Rust nightly.
- Pour honggfuzz : les bibliothèques système `binutils-dev` et `libunwind-dev`
  (noms des paquets Debian et Ubuntu).

### Critère de réussite

Pour chaque moteur : l'exécution s'arrête à la limite de temps et ne signale
aucun plantage. Une entrée de plantage est un cas de test. L'ajouter au corpus
ou à un test unitaire, puis corriger l'analyseur.

### CI

| Moteur     | Workflow et tâche                  | Ce que fait la tâche                                   |
| ---------- | ---------------------------------- | ------------------------------------------------------ |
| cargo-fuzz | `deep-testing.yml`, tâche `fuzz`   | fuzze chaque cible pendant 15 minutes                  |
| honggfuzz  | `deep-testing.yml`, `fuzz-engines` | construit les cibles                                   |
| AFL++      | `deep-testing.yml`, `fuzz-engines` | construit les cibles                                   |
| test-fuzz  | `deep-testing.yml`, `fuzz-engines` | capture le corpus, fuzze chaque enveloppe pendant 60 s |

En cas d'échec, la tâche `fuzz` téléverse les entrées de plantage comme artefact
`fuzz-artifacts-<target>`.

### §5.1 cargo-fuzz (libFuzzer)

1. Installer cargo-fuzz.

   ```bash
   cargo install cargo-fuzz --locked
   ```

2. Aller dans la crate principale.

   ```bash
   cd crates/bomscan-core
   ```

3. Créer un répertoire de travail pour les nouvelles entrées du corpus.

   ```bash
   mkdir -p /tmp/corpus
   ```

4. Fuzzer une cible pendant 15 minutes, comme la tâche nocturne. Utiliser le
   corpus initial comme second répertoire de corpus.

   ```bash
   cargo +nightly fuzz run fuzz_cyclonedx_json /tmp/corpus fuzz/corpus/fuzz_cyclonedx_json -- -max_total_time=900
   ```

5. Répéter les étapes 3 et 4 pour `cyclonedx_xml`, `spdx_json` et
   `spdx_tag_value`.

cargo-fuzz écrit une entrée de plantage dans
`crates/bomscan-core/fuzz/artifacts/`.

### §5.2 honggfuzz

1. Installer les bibliothèques système.

   ```bash
   sudo apt-get install -y binutils-dev libunwind-dev
   ```

2. Installer cargo-hongg.

   ```bash
   cargo install cargo-hongg --locked
   ```

3. Aller dans l'espace de travail honggfuzz.

   ```bash
   cd crates/bomscan-core/hfuzz
   ```

4. Construire les cibles. C'est l'étape que la tâche nocturne exécute.

   ```bash
   cargo build
   ```

5. Fuzzer une cible. Arrêter l'exécution avec Ctrl+C.

   ```bash
   cargo hongg run hfuzz_cyclonedx_json
   ```

### §5.3 AFL++

1. Installer cargo-afl.

   ```bash
   cargo install cargo-afl --version 0.18.2 --locked
   ```

2. Aller dans l'espace de travail AFL++.

   ```bash
   cd crates/bomscan-core/afl
   ```

3. Construire AFL++ et les cibles. C'est l'étape que la tâche nocturne exécute.

   ```bash
   cargo afl config --build --force && cargo afl build
   ```

4. Fuzzer une cible à partir du corpus initial commun. Arrêter l'exécution avec
   Ctrl+C.

   ```bash
   cargo afl fuzz -i ../fuzz/corpus/fuzz_spdx_json -o out target/debug/afl_spdx_json
   ```

AFL++ écrit les entrées de plantage dans `out/default/crashes/`.

### §5.4 test-fuzz

Le `cargo-test-fuzz` installé doit avoir la même version que la dépendance de
développement `test-fuzz` (8.1.1).

1. Installer cargo-test-fuzz.

   ```bash
   cargo install cargo-test-fuzz --version 8.1.1 --locked
   ```

2. Capturer le corpus à partir des fichiers initiaux. Le test unitaire
   `parser::tests::test_fuzz_wrappers_take_the_seed_corpus` appelle chaque
   enveloppe avec le corpus initial.

   ```bash
   cargo test -p bomscan-core --lib parser::tests::test_fuzz_wrappers
   ```

3. Fuzzer chaque enveloppe pendant 60 secondes, comme la tâche nocturne.

   ```bash
   for t in tf_cyclonedx_json tf_cyclonedx_xml tf_spdx_json tf_spdx_tag_value; do cargo test-fuzz -p bomscan-core --exact --exit-code --max-total-time 60 "parser::fuzz_drive::$t"; done
   ```

## §6 Vérification de modèle avec Kani

### Objectif

Kani prouve des propriétés de la comparaison de versions pour toutes les entrées
à l'intérieur d'une borne, pas seulement pour des échantillons. Un ordre de
versions ou un contrôle de plage erroné fait signaler une CVE pour une version
corrigée, ou fait manquer une version vulnérable.

### Prérequis

- Kani 0.68.0. Utiliser cette version épinglée.
- Les preuves ne compilent que sous `cfg(kani)`. `cargo test` ne les exécute
  pas.

### Séquence

1. Installer Kani dans la version épinglée.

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

### Critère de réussite

La commande se termine avec le code 0. Kani signale `VERIFICATION:- SUCCESSFUL`
pour chaque harnais et se termine par cette ligne de synthèse :

```text
Complete - 4 successfully verified harnesses, 0 failures, 4 total.
```

### CI

`deep-testing.yml`, tâche `kani`, exécute la même séquence chaque nuit.

### Inventaire

Les 4 harnais de preuve se trouvent dans le module `proofs` de
`crates/bomscan-core/src/version.rs`.

| Preuve                              | Propriété et borne                                                                |
| ----------------------------------- | --------------------------------------------------------------------------------- |
| `order_agrees_with_eq`              | `Ord` concorde avec `Eq` et est antisymétrique ; quatre segments dans 0..=255     |
| `half_open_range_agrees_with_order` | `[lo, hi)` contient `v` exactement quand `lo <= v < hi` ; segments dans 0..=255   |
| `unparsed_range_matches_nothing`    | une plage avec une borne non analysée ne correspond à rien ; toute forme de plage |
| `numeric_part_is_total`             | `parse_numeric_part` ne panique jamais ; toute entrée d'exactement 3 octets       |

## §7 Comportement indéfini avec Miri

### Objectif

Miri exécute les tests dans un interpréteur qui détecte le comportement
indéfini, par exemple un accès hors limites ou un pointeur invalide. Il exécute
les modules purs `version`, `license` et `parser` de `bomscan-core`. SQLite
(code C) et le code réseau ne peuvent pas s'exécuter sous Miri.

### Prérequis

- La chaîne d'outils Rust nightly avec le composant `miri`.

### Séquence

1. Installer le composant Miri.

   ```bash
   rustup +nightly component add miri
   ```

2. Exécuter les tests des modules purs sous Miri. La commande ignore les tests
   test-fuzz, car ils lancent des processus.

   ```bash
   MIRIFLAGS=-Zmiri-disable-isolation PROPTEST_CASES=16 cargo +nightly miri test -p bomscan-core --lib -- version:: license:: parser:: --skip auto_generate --skip test_fuzz_wrappers
   ```

### Critère de réussite

La commande se termine avec le code 0. Miri ne signale aucun comportement
indéfini.

### CI

`deep-testing.yml`, tâche `miri`, exécute la même commande chaque nuit.

### Inventaire

Deux tests lisent de très grandes entrées et sont trop lents dans
l'interpréteur. Ils portent l'attribut `#[cfg_attr(miri, ignore)]`, donc Miri
les ignore :

- `parser::tests::file_size_limit_is_inclusive`
- `parser::tests::component_limit_is_inclusive`

`cargo test` (§1) exécute les deux tests.

## §8 Tests de mutation avec cargo-mutants

### Objectif

cargo-mutants modifie le code source par petites étapes, par exemple il remplace
`==` par `!=`, et exécute les tests pour chaque modification (un mutant). Un
mutant qu'aucun test ne détecte révèle une lacune de test. La couverture de
lignes ne peut pas révéler cette lacune.

### Prérequis

- La chaîne d'outils Rust stable.
- cargo-mutants et cargo-nextest. `.cargo/mutants.toml` définit
  `test_tool = "nextest"`.
- Le profil Cargo `mutants` dans le `Cargo.toml` racine. Il hérite de `test` et
  désactive les informations de débogage.
- Quelques heures de temps machine. La tâche nocturne a une limite de 360
  minutes.

### Séquence

1. Installer cargo-mutants et cargo-nextest.

   ```bash
   cargo install cargo-mutants cargo-nextest --locked
   ```

2. Exécuter les mutants de la crate principale.

   ```bash
   cargo mutants -p bomscan-core -j 4 --no-shuffle
   ```

3. Calculer le score de mutation à partir de `mutants.out/outcomes.json`.

   ```bash
   jq '100 * .caught / (.caught + .missed + .timeout)' mutants.out/outcomes.json
   ```

4. Lire `mutants.out/missed.txt`. Pour chaque mutant manqué, écrire un test qui
   échoue sur ce mutant.

### Critère de réussite

Le score de mutation `caught / (caught + missed + timeout)` est de 90 % ou plus.
Les mutants non viables (mutants qui ne compilent pas) ne comptent pas dans le
score.

### CI

`deep-testing.yml`, tâche `mutants`, exécute l'étape 2 chaque nuit, calcule le
score et échoue sous 90 %. La tâche téléverse `mutants.out/` comme artefact
`mutants-out`.

### Inventaire

`.cargo/mutants.toml` exclut ces chemins et fonctions de la mutation :

- les scripts de build, les tests, les bancs d'essai et les exemples ;
- les espaces de travail de fuzzing `fuzz/`, `hfuzz/` et `afl/` ;
- les implémentations de `Debug` et `Display` ;
- les preuves Kani (`proofs::`), car seul `cargo kani` les exécute ;
- les corps de fuzzing (`fuzz_drive::`), car leur seul contrôle est « pas de
  panique ».

L'exécution nocturne du 2026-12-19 sur le commit `7fd92fb` a mesuré 76 % sur
l'ensemble de `bomscan-core` : 787 mutants, 538 détectés, 167 manqués, 3
dépassements de délai et 79 non viables. Ce score est inférieur au seuil, la
tâche a donc échoué. La plupart des mutants manqués se trouvaient dans les
clients OSV.dev, NVD et CISA KEV, les générateurs de rapports et les fonctions
de la base qui dépendent de `$HOME` ; les tests ajoutés après cette exécution
les ciblent. Une exécution partielle antérieure a mesuré 99 % sur `version.rs`,
`parser/mod.rs` et `license/mod.rs` seuls (109 mutants, 98 détectés, 0 manqué, 1
dépassement de délai, 10 non viables).

L'exécution sur le commit `224ccfa`, avec ces tests, a mesuré 96,9 % : 858
mutants, 742 détectés, 18 non détectés, 6 timeouts et 92 non viables. 13 des 18
non détectés sont dans des fonctions qui ne font que passer l'adresse réelle
d'OSV.dev, de NVD ou de CISA KEV, ou la sortie standard réelle, à une fonction
testée (`query_batch`, `fetch_kev_lookup`, `match_vulnerabilities`, `render`). 2
ne peuvent pas changer le comportement. Les tests des 3 autres ont été ajoutés
après cette exécution.

## §9 Contrat de l'API HTTP avec Bruno

### Objectif

La collection Bruno contrôle le contrat HTTP de `bomscan-server` : codes d'état,
corps d'erreur, authentification, isolation des comptes, pagination, limites de
taille et routes inconnues. Toutes les options de `test/bruno/run.sh` sont
décrites dans [la référence de l'exécuteur](../test/bruno/run.README.md).

### Prérequis

- La chaîne d'outils Rust stable.
- `node`, `npm` et `curl`. L'exécuteur lance la CLI Bruno épinglée
  (`@usebruno/cli@3.2.2`) via `npm`.
- Le port 3000 sur `127.0.0.1` est libre.

L'exécuteur ne démarre pas le serveur. Le serveur crée `bomscan-server.db` dans
son répertoire de travail. Le démarrer dans un répertoire temporaire, pour que
la base de test ne pollue pas le clone.

### Séquence

1. Construire le serveur.

   ```bash
   cargo build --locked -p bomscan-server
   ```

2. Enregistrer le chemin du dépôt.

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

### Critère de réussite

`run.sh` se termine avec le code 0. Chaque dossier doit réussir, et le nombre de
requêtes exécutées par la CLI Bruno doit être égal au nombre de fichiers `.bru`
du dossier. Une exécution tronquée échoue. Les rapports JUnit et JSON se
trouvent dans `test/bruno/results/`, sauf si `BRUNO_RESULTS_DIR` définit un
autre répertoire.

### CI

`ci.yml`, tâche `bruno`, construit le serveur, le démarre, attend `/health`,
exécute `bash test/bruno/run.sh --no-emoji development` et arrête le serveur. La
tâche téléverse les rapports comme artefact `bruno-results`.

### Inventaire

La collection se trouve dans `test/bruno/collections/`. L'environnement est
`test/bruno/environments/development.bru`.

| Dossier  | Requêtes | Assertions de test | Périmètre                                                                       |
| -------- | -------- | ------------------ | ------------------------------------------------------------------------------- |
| `auth`   | 8        | 27                 | inscription, entrée en double et invalide, mauvaise méthode, limite de taille   |
| `health` | 3        | 9                  | contrôle de santé, mauvaise méthode, route inconnue                             |
| `scans`  | 21       | 64                 | identifiants, création, lecture, liste, pagination, isolation, limite de taille |
| Total    | 32       | 100                |                                                                                 |

## §10 Rendu des rapports et accessibilité avec Playwright

### Objectif

bomscan n'a pas d'interface web. Sa sortie pour navigateur est le rapport
d'analyse HTML et le rapport CRA de l'UE. La suite Playwright contrôle les deux
rapports dans Chromium, Firefox et WebKit : le contenu, l'injection de script,
l'absence de requêtes externes et WCAG 2.2 AA avec axe-core. Toutes les options
de `test/playwright/run.sh` sont décrites dans
[la référence de l'exécuteur](../test/playwright/run.README.md).

### Prérequis

- La chaîne d'outils Rust stable.
- `node`, `npm`, `sqlite3`, `openssl` et `curl`.
- Le port 8443 est libre. `PLAYWRIGHT_PORT` définit un autre port.

L'exécuteur construit une base de vulnérabilités de test à partir de
`test/fixtures/vuln-db.sql` dans un `HOME` temporaire. Il génère quatre rapports
hors ligne, les sert en HTTPS avec un certificat de développement local, exécute
la suite et arrête le serveur.

### Séquence

1. Construire la CLI.

   ```bash
   cargo build --locked -p bomscan
   ```

2. Aller dans le répertoire de la suite.

   ```bash
   cd test/playwright
   ```

3. Installer les paquets npm épinglés.

   ```bash
   npm ci
   ```

4. Installer les trois navigateurs.

   ```bash
   npm run install:browser
   ```

5. Contrôler les types de la suite.

   ```bash
   npm run typecheck
   ```

6. Revenir à la racine du dépôt.

   ```bash
   cd ../..
   ```

7. Générer les rapports et exécuter la suite.

   ```bash
   bash test/playwright/run.sh
   ```

### Critère de réussite

`run.sh` se termine avec le code 0 et Playwright affiche `30 passed`. Pour voir
le rapport HTML de la dernière exécution, lancer `npm run report` dans
`test/playwright`.

### CI

`ci.yml`, tâche `playwright`, installe les navigateurs avec leurs dépendances
système, contrôle les types de la suite et exécute
`bash test/playwright/run.sh --no-emoji`. La tâche téléverse
`playwright-report/` et `test-results/` comme artefact `playwright-report`.

### Inventaire

`test/playwright/tests/reports.spec.ts` contient 10 tests. Chaque test s'exécute
dans 3 projets de navigateur (`chromium`, `firefox`, `webkit`), une exécution
compte donc 30 tests. Les versions sont épinglées : `@playwright/test` 1.65.2 et
`@axe-core/playwright` 4.14.1.

| Groupe                                | Tests | Contrôle                                                                            |
| ------------------------------------- | ----- | ----------------------------------------------------------------------------------- |
| rapport d'analyse HTML                | 1     | synthèse, composants, vulnérabilités et problèmes de licence                        |
| rapport CRA de l'UE                   | 1     | identification du produit et liste de contrôle                                      |
| injection de script                   | 4     | les charges utiles dans le SBOM, la base et les métadonnées s'affichent comme texte |
| rapports autonomes                    | 2     | un rapport ne charge rien d'autre que lui-même                                      |
| accessibilité (WCAG 2.2 AA, axe-core) | 2     | aucune violation de WCAG 2.2 AA                                                     |

## §11 Scripts shell et tests bats associés

### Objectif

Chaque script Bash du dépôt a un fichier de test `.bats` voisin et un
`.README.md` voisin. Les contrôles trouvent les erreurs de syntaxe, les
remarques de ShellCheck et les changements du contrat en ligne de commande des
scripts.

### Prérequis

- Bash, ShellCheck et bats 1.5.0 ou ultérieur.
- Facultatif : shfmt. Sans shfmt, les tests shfmt sont ignorés.

### Séquence

1. Contrôler la syntaxe des scripts.

   ```bash
   bash -n scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

2. Exécuter ShellCheck avec tous les contrôles facultatifs.

   ```bash
   shellcheck -o all scripts/verify_elf_hardening.sh test/bruno/run.sh test/playwright/run.sh
   ```

3. Exécuter les tests bats.

   ```bash
   bats scripts/verify_elf_hardening.bats test/bruno/run.bats test/playwright/run.bats
   ```

### Critère de réussite

Les trois commandes se terminent avec le code 0. bats affiche `1..183` et aucune
ligne qui commence par `not ok`. Un test qui ne trouve pas un outil facultatif
affiche `# skip` et n'échoue pas.

### CI

`ci.yml`, tâche `shell`, exécute les trois commandes.

### Inventaire

| Script                            | Fichier bats                        | Tests |
| --------------------------------- | ----------------------------------- | ----- |
| `scripts/verify_elf_hardening.sh` | `scripts/verify_elf_hardening.bats` | 63    |
| `test/bruno/run.sh`               | `test/bruno/run.bats`               | 59    |
| `test/playwright/run.sh`          | `test/playwright/run.bats`          | 61    |
| Total                             |                                     | 183   |

## §12 Contrôle du durcissement ELF

### Objectif

`scripts/verify_elf_hardening.sh` lit des exécutables ELF Linux avec `readelf`
et contrôle quatre propriétés : PIE, RELRO, Full RELRO et une pile non
exécutable (NX). Les options de compilation sont de la configuration. Le binaire
est la preuve. Un fichier absent, un lien symbolique ou un fichier que `readelf`
ne peut pas lire est un échec. Les détails sont décrits dans
[la référence du script](../scripts/verify_elf_hardening.README.md).

### Prérequis

- Linux avec GNU binutils (`readelf`).
- La chaîne d'outils Rust stable avec la cible `x86_64-unknown-linux-gnu`.

### Séquence

1. Construire les binaires de release pour la cible Linux.

   ```bash
   cargo build --release --locked --target x86_64-unknown-linux-gnu -p bomscan -p bomscan-server
   ```

2. Contrôler les deux binaires.

   ```bash
   bash scripts/verify_elf_hardening.sh target/x86_64-unknown-linux-gnu/release/bomscan target/x86_64-unknown-linux-gnu/release/bomscan-server
   ```

### Critère de réussite

Code de sortie 0 : chaque binaire a réussi les quatre contrôles. Code de sortie
1 : au moins un contrôle a échoué.

### CI

`ci.yml`, tâche `elf-hardening`, construit et contrôle les binaires de release
pour deux cibles : `bomscan` et `bomscan-server` pour
`x86_64-unknown-linux-gnu`, et `bomscan` pour `aarch64-unknown-linux-musl`
(construit avec `cross`). Le workflow de release exécute le même contrôle sur
chaque binaire Linux avant de l'empaqueter.

## §13 Écarts par rapport à la Definition of done

La Definition of done de ndaal pour le code Rust exige plus de couches de test
que ce dépôt n'en a. Cette section consigne les écarts. Ce n'est pas une
procédure : aucune de ces séquences n'existe encore dans le dépôt.

| Exigence de la Definition of done                                                                                                         | État dans ce dépôt                                                                                                                                                                                                         |
| ----------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Passe sqlmap pour chaque point de terminaison qui reçoit des entrées dynamiques                                                           | Aucune séquence sqlmap. `GET /api/v1/scans` accepte `limit` et `offset`, et les corps JSON de `POST /api/v1/auth/register` et `POST /api/v1/scans` sont des entrées dynamiques. Le serveur stocke les données dans SQLite. |
| Couverture de lignes de 85 % ou plus (`cargo tarpaulin --fail-under 85`)                                                                  | Aucune mesure de couverture et aucune porte de couverture.                                                                                                                                                                 |
| Score de mutation de 90 % ou plus sur chaque crate                                                                                        | La porte nocturne ne couvre que `bomscan-core`. `bomscan` (CLI) et `bomscan-server` ne sont pas mutés.                                                                                                                     |
| Test TLS avec testssl.sh                                                                                                                  | Aucun test TLS. `bomscan-server` sert du HTTP simple sur le port 3000 et n'a pas d'écouteur TLS.                                                                                                                           |
| Test de charge (goose ou oha)                                                                                                             | Aucun test de charge.                                                                                                                                                                                                      |
| Analyse DAST (OWASP ZAP ou un autre scanner)                                                                                              | Aucune analyse DAST.                                                                                                                                                                                                       |
| Cas de base Bruno pour les requêtes conditionnelles et les `_links` HATEOAS                                                               | Pas encore applicable : l'API n'envoie ni `ETag` ni `_links`. La suite Bruno couvre les autres cas de base.                                                                                                                |
| Scripts d'exécution des portes dans `tests/scripts/` (par exemple `test_proptest.sh`, `test_fuzzing_targets.sh`, `test_cargo_mutants.sh`) | Absents. Les workflows de CI appellent les outils directement.                                                                                                                                                             |
| Exécutions de fuzzing avec chaque moteur (skills/rust-fuzzing)                                                                            | Seul cargo-fuzz fuzze en CI. Les tâches honggfuzz et AFL++ construisent les cibles mais ne fuzzent pas.                                                                                                                    |

## Références

Spécifications et services :

- [Spécification SPDX 2.3](https://spdx.github.io/spdx-spec/v2.3/)
- [Vue d'ensemble de la spécification CycloneDX](https://cyclonedx.org/specification/overview/)
- [Documentation de l'API OSV.dev](https://google.github.io/osv.dev/api/)
- [API NVD Vulnerability 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [Demande de clé d'API NVD](https://nvd.nist.gov/developers/request-an-api-key)
- [Catalogue CISA des Known Exploited Vulnerabilities](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
- [NISTIR 7695 : spécification de nommage CPE 2.3](https://csrc.nist.gov/pubs/ir/7695/final)
- [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/)
- [ASD-STE100 Simplified Technical English](https://www.asd-ste100.org/)

Outils :

- [Le livre Cargo : `cargo test` et `cargo bench`](https://doc.rust-lang.org/cargo/)
- [Le livre rustdoc : tests de documentation](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
- [Le livre proptest](https://proptest-rs.github.io/proptest/)
- [Rust Fuzz Book : cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)
- [Options de libFuzzer](https://llvm.org/docs/LibFuzzer.html)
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
- [Manuel de jq](https://jqlang.org/manual/)
- [SQLite : la commande `sqlite3`](https://sqlite.org/cli.html)
- [Manuel de curl](https://curl.se/docs/manpage.html)

Documents associés dans ce dépôt :

- [Guide du développeur](Developer_Guide.fr.md)
- [Référence de bomscan : commandes, options et API HTTP](../REFERENCE.md)
- [Guide de contribution](../CONTRIBUTING.md)
- [Référence de l'exécuteur Bruno](../test/bruno/run.README.md)
- [Référence de l'exécuteur Playwright](../test/playwright/run.README.md)
- [Référence du script de durcissement ELF](../scripts/verify_elf_hardening.README.md)
- [Documentation d'architecture arc42](arc42/en/)
