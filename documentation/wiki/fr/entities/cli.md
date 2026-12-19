---
title: Point d'entrée de la CLI
type: entity
paths:
  - crates/bomscan-cli/src/main.rs
  - crates/bomscan-cli/src/cli.rs
  - crates/bomscan-cli/src/init.rs
  - crates/bomscan-cli/src/lib.rs
  - crates/bomscan-cli/Cargo.toml
status: current
verified_commit: f5af823
created: 2026-12-19
updated: 2026-12-19
tags: [cli, clap, scan, init]
---

Le binaire `bomscan` : l'analyse des arguments, les commandes `scan`,
`validate`, `db`, `init` et `version`, et les codes de sortie.

## Emplacement

- `crates/bomscan-cli/src/main.rs` : `main`, `run_update` et le module
  `commands`, avec une fonction par commande.
- `crates/bomscan-cli/src/cli.rs` : les définitions clap (`Cli`, `Commands`,
  `ScanArgs`, `DbCommands`, `InitArgs`) et leurs tests.
- `crates/bomscan-cli/src/init.rs` : `bomscan init`.
- `crates/bomscan-cli/src/lib.rs` : la cible de bibliothèque `bomscan_cli`, qui
  expose `cli` et `updater` pour que les tests, proptest et les cibles de
  fuzzing puissent y accéder.
- Le paquet s'appelle `bomscan` ; `Cargo.toml` contient aussi les métadonnées
  `cargo-binstall`.

## Fonctionnement

- L'allocateur global est `mimalloc` en mode sécurisé. La journalisation passe
  par `tracing-subscriber` avec des filtres de style `RUST_LOG` (`EnvFilter`).
- `--check-update` et `--self-update` sont traités en premier et terminent le
  processus (voir [self-update](self-update.md)). Sans sous-commande, l'aide est
  affichée et le programme se termine avec le code 2.

### `scan`

1. `--sync` sans clé d'API est une erreur.
2. Avec `--offline` : la base est `--db PATH`, ou `db::default_db_path()` sans
   l'option. Une base de 30 jours ou plus arrête l'analyse avec le code de
   sortie 2, sauf si `--allow-stale` est donné ; à partir de 7 jours, un
   avertissement est affiché (`db::staleness_days_of`). `--db` sans `--offline`
   est une erreur d'utilisation de clap (`requires = "offline"`).
3. `parser::parse_sbom` ; une erreur d'analyse ou zéro composant termine le
   programme avec le code 2.
4. En ligne : `vuln::match_vulnerabilities(components, --nvd)`. Hors ligne :
   `vuln::match_offline_with_path` sur la même base. Les lacunes sont affichées
   sur stderr sous la forme « SCAN INCOMPLETE ».
5. `license::check`, puis `AnalysisReport::new(...)` avec les lacunes,
   l'indicateur hors ligne et la liste des composants non vérifiés.
6. `report::render_with_product` dans le `--format` choisi. Pour `cra`, un
   avertissement nomme les options de produit manquantes.
7. En option, `--badge <path>` et `--sync` (POST vers `<server>/api/v1/scans`
   avec une clé Bearer ; `--server` vaut par défaut `https://api.shieldbom.com`,
   variable d'environnement `BOMSCAN_SERVER_URL` ; clé depuis `--api-key` ou
   `BOMSCAN_API_KEY`).
8. Sortie avec `AnalysisReport::exit_code(--severity)` ; le seuil par défaut est
   `medium`.

### Autres commandes

- `validate <file>` : analyse seule ; code de sortie 0 ou 2.
- `db update | info | export <output> | import <file>` : voir
  [local-database](local-database.md). Un `db update` incomplet se termine avec
  le code 2.
- `init [--ci github|gitlab|none] [--force] [-y]` : écrit `bomscan.toml` et,
  pour `github`, `.github/workflows/bomscan.yml`, pour `gitlab`,
  `gitlab-bomscan.yml`. Les écritures passent par [capfs](capfs.md) dans le
  répertoire courant ; un fichier existant est une erreur sans `--force`.
- `version` : affiche `bomscan <version>`.

## Mises en garde

- `--db` était analysé mais jamais lu jusqu'à f5af823 (dette arc42 D1) ; les
  tests de `crates/bomscan-cli/tests/offline_db_cli.rs` le couvrent désormais.

## Comment étendre

- Une nouvelle option va dans `cli.rs` ; les tests unitaires de ce fichier
  contrôlent la définition clap (`Cli::command().debug_assert()`) et le texte
  d'aide.
- Une nouvelle commande nécessite une variante de `Commands`, une branche de
  `match` dans `main` et une fonction dans `commands`.
- Les tests de bout en bout de la ligne de commande se trouvent dans
  `crates/bomscan-cli/tests/`.
- Cibles de fuzzing pour l'analyseur de la ligne de commande et les fonctions de
  mise à jour : `crates/bomscan-cli/fuzz/fuzz_targets/` (`fuzz_cli_parse`,
  `fuzz_sha256sums`, `fuzz_versions`).

## Voir aussi

- [self-update](self-update.md)
- [report](report.md)
- [scan-completeness](../concepts/scan-completeness.md)
- [Guide de l'utilisateur](../../../User_Guide.fr.md)
- [REFERENCE.md](../../../../REFERENCE.md)
