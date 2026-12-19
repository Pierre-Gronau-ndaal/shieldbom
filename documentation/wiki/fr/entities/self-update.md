---
title: Mise à jour automatique
type: entity
paths:
  - crates/bomscan-cli/src/updater.rs
  - crates/bomscan-cli/tests/updater_transport.rs
  - crates/bomscan-cli/tests/updater_live.rs
  - crates/bomscan-cli/tests/update_cli.rs
  - crates/bomscan-cli/tests/self_update_is_mandatory.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [self-update, release, checksums]
---

`bomscan --check-update` et `bomscan --self-update` : trouver, télécharger,
vérifier et installer une version plus récente depuis l'hôte de publication
GitLab.

## Emplacement

`crates/bomscan-cli/src/updater.rs`, appelé depuis `run_update` dans
`crates/bomscan-cli/src/main.rs`.

## Fonctionnement

- Hôte de publication : `https://gitlab.com`, projet
  `vPierre/ndaal_public_bomscan` (`DEFAULT_HOST`, `REPO_OWNER`, `REPO_NAME`).
- `check()` indique si une version stable plus récente existe.
  `perform(disabled)` télécharge le fichier pour la cible en cours d'exécution,
  contrôle son SHA-256 par rapport à `bomscan-<version>-SHA256SUMS.txt` de la
  même version et remplace l'exécutable.
- Le contrôle se fait par rapport à un manifeste de sommes de contrôle, et non à
  une signature. La documentation du module énonce cette limite : celui qui peut
  réécrire le binaire à la source peut aussi réécrire le manifeste.
- Noms des fichiers : `bomscan-<version>-<triple>`, avec `.exe` sous Windows
  (`asset_name`). `KNOWN_TARGETS` liste les six *target triples* publiés.
- Limites : téléchargement de 64 MiB au plus, fichier de sommes de contrôle de
  64 KiB au plus, 5 redirections au plus et uniquement vers `https`
  (`redirect_allowed`), 30 secondes par requête et 300 secondes par
  téléchargement.
- Le client HTTP est `bomscan_core::http::blocking_client_builder` (voir
  [http-tls](http-tls.md)). `check` et `perform` s'exécutent sur leur propre
  thread du système (`on_own_thread`), car `reqwest::blocking` panique dans
  l'environnement d'exécution tokio de `main`.
- `--no-self-update` ou une valeur vraie dans `BOMSCAN_NO_SELF_UPDATE` (`1`,
  `true`, `yes`, `on`) refuse `--self-update`.

### Codes de sortie

| Code | Constante                 | Signification                                       |
| ---- | ------------------------- | --------------------------------------------------- |
| 0    | `EXIT_OK`                 | À jour, mis à jour, ou hôte injoignable.            |
| 1    | `EXIT_UPDATE_FAILED`      | `--self-update` a échoué ; binaire inchangé.        |
| 3    | `EXIT_DISABLED_BY_POLICY` | `--self-update` refusé par la politique.            |
| 10   | `EXIT_UPDATE_AVAILABLE`   | `--check-update` a trouvé une version plus récente. |

## Comment étendre

- Les fonctions pures (`asset_name`, `sums_asset_name`, `is_newer`,
  `pick_latest`, `parse_sha256sums`, `env_flag_on`, `self_update_disabled`,
  `redirect_allowed`) portent des tests unitaires et des invariants proptest.
- `check_with` et `perform_with` reçoivent un `HttpClient` ; les tests de
  `tests/updater_transport.rs` passent un transport préparé, sans réseau.
- `tests/updater_live.rs` s'exécute contre l'hôte réel et est ignoré par défaut.
- `tests/self_update_is_mandatory.rs` ne compile plus si `self_update` devient
  facultatif ; le module ne doit jamais passer derrière une fonctionnalité
  cargo.

## Voir aussi

- [cli](cli.md)
- [http-tls](http-tls.md)
- [Guide d'administration](../../../Administrator_Guide.fr.md)
