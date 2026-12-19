---
title: HTTP clients and TLS policy
type: entity
paths:
  - crates/bomscan-core/src/http.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [http, tls, rustls, ring]
---

One place builds every outbound HTTP client, with one TLS policy.

## Where

`crates/bomscan-core/src/http.rs`.

## What it does

- `client_builder()` returns an async `reqwest::ClientBuilder`;
  `blocking_client_builder()` returns the blocking variant. Callers add
  timeouts, headers and the user agent.
- TLS uses `rustls` with the *ring* crypto provider, installed once per process
  (`install_ring_provider`). If another provider was installed first, it stays.
- Only the Mozilla roots bundled in the binary (`webpki-root-certs`) are trusted
  (`tls_certs_only`). The operating system trust store is never read, so a
  static binary behaves the same on every host.
- *ring* has no post-quantum key exchange; the module comment records the
  decision to keep it to avoid the aws-lc C build in the static musl release.

## Key callers

- [osv-client](osv-client.md), [nvd-client](nvd-client.md), the KEV client
  ([vuln-router](vuln-router.md)) and `db update`
  ([local-database](local-database.md)).
- `scan --sync` in `crates/bomscan-cli/src/main.rs`.
- The self-updater (`default_client` in `crates/bomscan-cli/src/updater.rs`)
  uses the blocking builder; see [self-update](self-update.md).

## How to extend

- Never build a `reqwest` client directly; start from these builders.
- A blocking client must not be built or used on a tokio worker thread.
- The workspace `Cargo.toml` keeps `reqwest` on `rustls-no-provider` and
  `self_update` without its `rustls` feature, so no second TLS stack enters the
  build.

## Related

- [self-update](self-update.md)
- [Cryptographic inventory](../../../owasp-asvs/cryptographic-inventory.md)
