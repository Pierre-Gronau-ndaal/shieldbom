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

Eine kleine HTTP-API, die mit `bomscan scan --sync` hochgeladene Scan-Ergebnisse
speichert. Das Crate hat `publish = false`.

## Wo

`crates/bomscan-server/`. Binärprogramm `bomscan-server` aus `src/main.rs`.

## Was es tut

- Lauscht auf `0.0.0.0:3000` und öffnet die SQLite-Datei `bomscan-server.db` im
  Arbeitsverzeichnis; eine einzige `Mutex<Connection>` teilen sich alle Handler.
- Tabellen (`db::init`): `accounts`, `api_keys` und `scans`.
- Routen (`routes::router`):

| Methode | Pfad                    | Authentifizierung | Handler            |
| ------- | ----------------------- | ----------------- | ------------------ |
| GET     | `/health`               | keine             | `health`           |
| POST    | `/api/v1/auth/register` | keine             | `auth::register`   |
| POST    | `/api/v1/scans`         | Bearer            | `scans::create`    |
| GET     | `/api/v1/scans`         | Bearer            | `scans::list`      |
| GET     | `/api/v1/scans/{id}`    | Bearer            | `scans::get_by_id` |

- API-Schlüssel: `sk_live_` plus 40 Hexadezimalzeichen aus `rand`
  (`generate_api_key`). Der Server speichert die ersten 15 Zeichen als Präfix
  und den SHA-256-Hash, nie den Schlüssel. `require_api_key` prüft den Header
  `Authorization: Bearer` und fügt der Anfrage die Konto-ID hinzu.
- Ein Scan ist nur für das Konto sichtbar, das ihn hochgeladen hat.
- `scans::list` blättert mit `limit` (Standard 20, begrenzt auf 1..100) und
  `offset` (mindestens 0); siehe `page_bounds`.

## Wie erweitern

- Neue geschützte Routen kommen in den Router `protected` in `routes/mod.rs`,
  damit die Middleware für API-Schlüssel greift.
- Die Bruno-Sammlung in `test/bruno/collections/` (`health`, `auth`, `scans`)
  läuft in CI gegen einen laufenden Server (`.github/workflows/ci.yml`, Job
  "Bruno API tests").

## Verwandte Seiten

- [cli](cli.md) (`--sync`)
- [testing-strategy](../concepts/testing-strategy.md)
- [Bedrohungsmodell](../../../threat-model/stride.md)
