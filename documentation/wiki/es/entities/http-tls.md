---
title: Clientes HTTP y política TLS
type: entity
paths:
  - crates/bomscan-core/src/http.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [http, tls, rustls, ring]
---

Un único lugar construye todos los clientes HTTP salientes, con una única
política TLS.

## Dónde

`crates/bomscan-core/src/http.rs`.

## Qué hace

- `client_builder()` devuelve un `reqwest::ClientBuilder` asíncrono;
  `blocking_client_builder()` devuelve la variante bloqueante. Los llamantes
  añaden los tiempos de espera, las cabeceras y el agente de usuario.
- TLS usa `rustls` con el proveedor criptográfico *ring*, instalado una vez por
  proceso (`install_ring_provider`). Si antes se instaló otro proveedor, se
  mantiene.
- Solo se confía en las raíces de Mozilla incluidas en el binario
  (`webpki-root-certs`) (`tls_certs_only`). El almacén de confianza del sistema
  operativo nunca se lee, de modo que un binario estático se comporta igual en
  todos los equipos.
- *ring* no tiene intercambio de claves poscuántico; el comentario del módulo
  registra la decisión de mantenerlo para evitar la compilación en C de aws-lc
  en la versión estática para musl.

## Llamantes principales

- [osv-client](osv-client.md), [nvd-client](nvd-client.md), el cliente de KEV
  ([vuln-router](vuln-router.md)) y `db update`
  ([local-database](local-database.md)).
- `scan --sync` en `crates/bomscan-cli/src/main.rs`.
- El autoactualizador (`default_client` en `crates/bomscan-cli/src/updater.rs`)
  usa el constructor bloqueante; véase [self-update](self-update.md).

## Cómo ampliarlo

- No construir nunca un cliente `reqwest` directamente; partir de estos
  constructores.
- Un cliente bloqueante no debe construirse ni usarse en un hilo de trabajo de
  tokio.
- El `Cargo.toml` del espacio de trabajo mantiene `reqwest` en
  `rustls-no-provider` y `self_update` sin su característica `rustls`, para que
  no entre una segunda pila TLS en la compilación.

## Relacionado

- [self-update](self-update.md)
- [Inventario criptográfico](../../../owasp-asvs/cryptographic-inventory.md)
