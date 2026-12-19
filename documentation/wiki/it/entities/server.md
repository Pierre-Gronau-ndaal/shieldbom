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

Una piccola API HTTP che conserva i risultati delle analisi caricati con
`bomscan scan --sync`. Il crate ha `publish = false`.

## Dove

`crates/bomscan-server/`. Binario `bomscan-server` da `src/main.rs`.

## Che cosa fa

- È in ascolto su `0.0.0.0:3000` e apre il file SQLite `bomscan-server.db` nella
  directory di lavoro; un solo `Mutex<Connection>` è condiviso da tutti i
  gestori.
- Tabelle (`db::init`): `accounts`, `api_keys` e `scans`.
- Route (`routes::router`):

| Metodo | Percorso                | Autenticazione | Gestore            |
| ------ | ----------------------- | -------------- | ------------------ |
| GET    | `/health`               | nessuna        | `health`           |
| POST   | `/api/v1/auth/register` | nessuna        | `auth::register`   |
| POST   | `/api/v1/scans`         | Bearer         | `scans::create`    |
| GET    | `/api/v1/scans`         | Bearer         | `scans::list`      |
| GET    | `/api/v1/scans/{id}`    | Bearer         | `scans::get_by_id` |

- Chiavi API: `sk_live_` più 40 caratteri esadecimali da `rand`
  (`generate_api_key`). Il server conserva i primi 15 caratteri come prefisso e
  l'hash SHA-256, mai la chiave. `require_api_key` verifica l'intestazione
  `Authorization: Bearer` e aggiunge l'ID dell'account alla richiesta.
- Un'analisi è visibile solo all'account che l'ha caricata.
- `scans::list` pagina con `limit` (predefinito 20, limitato a 1..100) e
  `offset` (almeno 0); vedere `page_bounds`.

## Come estenderlo

- Le nuove route protette vanno nel router `protected` in `routes/mod.rs`, così
  che si applichi il middleware delle chiavi API.
- La collezione Bruno in `test/bruno/collections/` (`health`, `auth`, `scans`)
  viene eseguita contro un server attivo nella CI (`.github/workflows/ci.yml`,
  job "Bruno API tests").

## Correlati

- [cli](cli.md) (`--sync`)
- [testing-strategy](../concepts/testing-strategy.md)
- [Modello delle minacce](../../../threat-model/stride.md)
