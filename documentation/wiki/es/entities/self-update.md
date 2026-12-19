---
title: Autoactualización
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

`bomscan --check-update` y `bomscan --self-update`: buscar, descargar, verificar
e instalar una versión más reciente desde el servidor de versiones de GitLab.

## Dónde

`crates/bomscan-cli/src/updater.rs`, llamado desde `run_update` en
`crates/bomscan-cli/src/main.rs`.

## Qué hace

- Servidor de versiones: `https://gitlab.com`, proyecto
  `vPierre/ndaal_public_bomscan` (`DEFAULT_HOST`, `REPO_OWNER`, `REPO_NAME`).
- `check()` informa de si existe una versión estable más reciente.
  `perform(disabled)` descarga el recurso para el objetivo en ejecución,
  comprueba su SHA-256 contra `bomscan-<version>-SHA256SUMS.txt` de la misma
  versión y sustituye el ejecutable.
- La comprobación se hace contra un manifiesto de sumas de verificación, no
  contra una firma. La documentación del módulo recoge este límite: quien pueda
  reescribir el binario en el origen también puede reescribir el manifiesto.
- Nombres de los recursos: `bomscan-<version>-<triple>`, con `.exe` en Windows
  (`asset_name`). `KNOWN_TARGETS` enumera los seis *target triples* publicados.
- Límites: descarga de 64 MiB como máximo, archivo de sumas de 64 KiB como
  máximo, 5 redirecciones como máximo y solo a `https` (`redirect_allowed`), 30
  segundos por petición y 300 segundos por descarga.
- El cliente HTTP es `bomscan_core::http::blocking_client_builder` (véase
  [http-tls](http-tls.md)). `check` y `perform` se ejecutan en su propio hilo
  del sistema operativo (`on_own_thread`), porque `reqwest::blocking` provoca un
  pánico dentro del runtime de tokio de `main`.
- `--no-self-update` o un valor verdadero en `BOMSCAN_NO_SELF_UPDATE` (`1`,
  `true`, `yes`, `on`) rechaza `--self-update`.

### Códigos de salida

| Código | Constante                 | Significado                                         |
| ------ | ------------------------- | --------------------------------------------------- |
| 0      | `EXIT_OK`                 | Al día, actualizado o servidor inalcanzable.        |
| 1      | `EXIT_UPDATE_FAILED`      | `--self-update` falló; el binario no cambia.        |
| 3      | `EXIT_DISABLED_BY_POLICY` | `--self-update` rechazado por la política.          |
| 10     | `EXIT_UPDATE_AVAILABLE`   | `--check-update` encontró una versión más reciente. |

## Cómo ampliarlo

- Las funciones puras (`asset_name`, `sums_asset_name`, `is_newer`,
  `pick_latest`, `parse_sha256sums`, `env_flag_on`, `self_update_disabled`,
  `redirect_allowed`) llevan pruebas unitarias e invariantes de proptest.
- `check_with` y `perform_with` reciben un `HttpClient`; las pruebas de
  `tests/updater_transport.rs` pasan un transporte con respuestas predefinidas,
  sin red.
- `tests/updater_live.rs` se ejecuta contra el servidor real y se ignora por
  defecto.
- `tests/self_update_is_mandatory.rs` deja de compilar si `self_update` pasa a
  ser opcional; el módulo nunca debe quedar detrás de una característica de
  cargo.

## Relacionado

- [cli](cli.md)
- [http-tls](http-tls.md)
- [Guía de administración](../../../Administrator_Guide.es.md)
