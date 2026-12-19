---
title: Modo sin conexión
type: concept
paths:
  - crates/bomscan-core/src/vuln/mod.rs
  - crates/bomscan-core/src/db/mod.rs
  - crates/bomscan-cli/src/main.rs
  - crates/bomscan-cli/tests/offline_db_cli.rs
status: current
verified_commit: f5af823
created: 2026-12-19
updated: 2026-12-19
tags: [offline, air-gap, db]
---

## Qué es

`bomscan scan --offline` comprueba los componentes solo contra la instantánea
SQLite local, para equipos sin acceso a la red.

## Cómo lo usa este proyecto

- `commands::scan` llama a `vuln::match_offline_with_path`, que a su vez llama a
  `db::lookup_offline_with_path`
  ([local-database](../entities/local-database.md)). La base de datos es
  `--db PATH`, o `~/.bomscan/vuln.db` sin la opción; la comprobación de
  antigüedad lee el mismo archivo.
- No se hace ninguna petición a OSV, NVD ni CISA KEV, por lo que `in_kev` nunca
  se establece.
- La ruta sin conexión no registra lagunas de análisis. Un componente para el
  que la instantánea no tiene datos no se señala. Por tanto, un análisis sin
  conexión no da por sí solo el código de salida 2; en su lugar,
  `AnalysisReport::offline` vale true, la tabla no imprime "No issues found." y
  la insignia muestra "offline scan" en gris (véase
  [scan-completeness](scan-completeness.md)).
- La CLI imprime una nota que indica que solo se consultó la instantánea local.
- Antigüedad (`db::staleness_days`): con 30 días o más el análisis se detiene
  con el código de salida 2, salvo con `--allow-stale`; con 7 días o más se
  emite una advertencia.
- La instantánea cubre solo los 16 paquetes semilla que descarga `db update`; la
  [Guía del usuario](../../../User_Guide.es.md) indica que un análisis sin
  conexión encuentra menos vulnerabilidades que uno en línea.

### Flujo de trabajo aislado

Según el comentario de documentación de `db::export`:

1. En una máquina conectada: `bomscan db update`.
2. `bomscan db export vuln-db.sqlite`.
3. Trasladar el archivo a la máquina aislada.
4. `bomscan db import vuln-db.sqlite` (se valida y después se sustituye de forma
   atómica).

Un archivo con una versión de esquema más reciente que la del bomscan en
ejecución se rechaza; uno más antiguo (bomscan 0.3.8 y anteriores) se lee sin
migración.

### Pruebas

`crates/bomscan-cli/tests/offline_db_cli.rs` ejecuta el binario real con un
`$HOME` privado: comprobación de la versión del esquema, una base de datos de la
0.3.8 y la correspondencia por PURL. `crates/bomscan-core/tests/db_home.rs`
cubre los puntos de entrada de la biblioteca basados en `$HOME`.

## Relacionado

- [local-database](../entities/local-database.md)
- [cli](../entities/cli.md)
- [Guía del administrador](../../../Administrator_Guide.es.md)
