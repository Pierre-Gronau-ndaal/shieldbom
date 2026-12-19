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

Una pequeña API HTTP que guarda los resultados de análisis subidos con
`bomscan scan --sync`. El crate tiene `publish = false`.

## Dónde

`crates/bomscan-server/`. El binario `bomscan-server` procede de `src/main.rs`.

## Qué hace

- Escucha en `0.0.0.0:3000` y abre el archivo SQLite `bomscan-server.db` en el
  directorio de trabajo; todos los manejadores comparten un único
  `Mutex<Connection>`.
- Tablas (`db::init`): `accounts`, `api_keys` y `scans`.
- Rutas (`routes::router`):

| Método | Ruta                    | Autenticación | Manejador          |
| ------ | ----------------------- | ------------- | ------------------ |
| GET    | `/health`               | ninguna       | `health`           |
| POST   | `/api/v1/auth/register` | ninguna       | `auth::register`   |
| POST   | `/api/v1/scans`         | Bearer        | `scans::create`    |
| GET    | `/api/v1/scans`         | Bearer        | `scans::list`      |
| GET    | `/api/v1/scans/{id}`    | Bearer        | `scans::get_by_id` |

- Claves de API: `sk_live_` más 40 caracteres hexadecimales de `rand`
  (`generate_api_key`). El servidor guarda los 15 primeros caracteres como
  prefijo y el hash SHA-256, nunca la clave. `require_api_key` comprueba la
  cabecera `Authorization: Bearer` y añade el identificador de cuenta a la
  petición.
- Un análisis solo es visible para la cuenta que lo subió.
- `scans::list` pagina con `limit` (por defecto 20, limitado a 1..100) y
  `offset` (al menos 0); véase `page_bounds`.

## Cómo ampliarlo

- Las rutas protegidas nuevas van en el enrutador `protected` de
  `routes/mod.rs`, para que se aplique el middleware de claves de API.
- La colección de Bruno de `test/bruno/collections/` (`health`, `auth`, `scans`)
  se ejecuta contra un servidor en marcha en CI (`.github/workflows/ci.yml`,
  trabajo "Bruno API tests").

## Relacionado

- [cli](cli.md) (`--sync`)
- [testing-strategy](../concepts/testing-strategy.md)
- [Modelo de amenazas](../../../threat-model/stride.md)
