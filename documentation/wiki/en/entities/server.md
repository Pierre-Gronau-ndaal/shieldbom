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

A small HTTP API that stores scan results uploaded with `bomscan scan --sync`.
The crate has `publish = false`.

## Where

`crates/bomscan-server/`. Binary `bomscan-server` from `src/main.rs`.

## What it does

- Listens on `0.0.0.0:3000` and opens the SQLite file `bomscan-server.db` in the
  working directory; one `Mutex<Connection>` is shared by all handlers.
- Tables (`db::init`): `accounts`, `api_keys` and `scans`.
- Routes (`routes::router`):

| Method | Path                    | Auth   | Handler            |
| ------ | ----------------------- | ------ | ------------------ |
| GET    | `/health`               | none   | `health`           |
| POST   | `/api/v1/auth/register` | none   | `auth::register`   |
| POST   | `/api/v1/scans`         | Bearer | `scans::create`    |
| GET    | `/api/v1/scans`         | Bearer | `scans::list`      |
| GET    | `/api/v1/scans/{id}`    | Bearer | `scans::get_by_id` |

- API keys: `sk_live_` plus 40 hex characters from `rand` (`generate_api_key`).
  The server stores the first 15 characters as a prefix and the SHA-256 hash,
  never the key. `require_api_key` checks the `Authorization: Bearer` header and
  adds the account ID to the request.
- A scan is visible only to the account that uploaded it.
- `scans::list` pages with `limit` (default 20, clamped to 1..100) and `offset`
  (at least 0); see `page_bounds`.

## How to extend

- New protected routes go into the `protected` router in `routes/mod.rs`, so the
  API key middleware applies.
- The Bruno collection in `test/bruno/collections/` (`health`, `auth`, `scans`)
  runs against a live server in CI (`.github/workflows/ci.yml`, job "Bruno API
  tests").

## Related

- [cli](cli.md) (`--sync`)
- [testing-strategy](../concepts/testing-strategy.md)
- [Threat model](../../../threat-model/stride.md)
