---
title: bomscan-server
type: entity
paths:
  - crates/bomscan-server/src/main.rs
  - crates/bomscan-server/src/db.rs
  - crates/bomscan-server/src/routes/mod.rs
  - crates/bomscan-server/src/routes/auth.rs
  - crates/bomscan-server/src/routes/scans.rs
  - crates/bomscan-server/src/errors.rs
  - crates/bomscan-server/Cargo.toml
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [server, axum, api]
---

Une petite API HTTP qui stocke les résultats d'analyse envoyés avec
`bomscan scan --sync`. La crate a `publish = false`.

## Emplacement

`crates/bomscan-server/`. Binaire `bomscan-server` issu de `src/main.rs`.

## Fonctionnement

- Écoute sur `0.0.0.0:3000` et ouvre le fichier SQLite `bomscan-server.db` dans
  le répertoire de travail ; un seul `Mutex<Connection>` est partagé par tous
  les gestionnaires.
- Tables (`db::init`) : `accounts`, `api_keys` et `scans`.
- Routes (`routes::router`) :

| Méthode | Chemin                  | Authentification | Gestionnaire       |
| ------- | ----------------------- | ---------------- | ------------------ |
| GET     | `/health`               | aucune           | `health`           |
| POST    | `/api/v1/auth/register` | aucune           | `auth::register`   |
| POST    | `/api/v1/scans`         | Bearer           | `scans::create`    |
| GET     | `/api/v1/scans`         | Bearer           | `scans::list`      |
| GET     | `/api/v1/scans/{id}`    | Bearer           | `scans::get_by_id` |

- Clés d'API : `sk_live_` suivi de 40 caractères hexadécimaux issus de `rand`
  (`generate_api_key`). Le serveur stocke les 15 premiers caractères comme
  préfixe et l'empreinte SHA-256, jamais la clé. `require_api_key` contrôle
  l'en-tête `Authorization: Bearer` et ajoute l'identifiant du compte à la
  requête.
- Une analyse n'est visible que pour le compte qui l'a envoyée.
- `scans::list` pagine avec `limit` (20 par défaut, limité à 1..100) et `offset`
  (au moins 0) ; voir `page_bounds`.

## Comment étendre

- Les nouvelles routes protégées vont dans le routeur `protected` de
  `routes/mod.rs`, pour que l'intergiciel de clé d'API s'applique.
- La collection Bruno de `test/bruno/collections/` (`health`, `auth`, `scans`)
  s'exécute contre un serveur actif en CI (`.github/workflows/ci.yml`, tâche
  « Bruno API tests »).

## Voir aussi

- [cli](cli.md) (`--sync`)
- [testing-strategy](../concepts/testing-strategy.md)
- [Modèle de menaces](../../../threat-model/stride.md)
