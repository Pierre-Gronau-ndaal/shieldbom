---
title: HTTP-Clients und TLS-Richtlinie
type: entity
paths:
  - crates/bomscan-core/src/http.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [http, tls, rustls, ring]
---

Eine einzige Stelle baut jeden ausgehenden HTTP-Client, mit einer einzigen
TLS-Richtlinie.

## Wo

`crates/bomscan-core/src/http.rs`.

## Was es tut

- `client_builder()` liefert einen asynchronen `reqwest::ClientBuilder`;
  `blocking_client_builder()` liefert die blockierende Variante. Die Aufrufer
  ergänzen Timeouts, Header und den User-Agent.
- TLS nutzt `rustls` mit dem Kryptoanbieter *ring*, einmal je Prozess
  installiert (`install_ring_provider`). Wurde vorher ein anderer Anbieter
  installiert, bleibt dieser.
- Nur die im Binärprogramm mitgelieferten Mozilla-Wurzelzertifikate
  (`webpki-root-certs`) gelten als vertrauenswürdig (`tls_certs_only`). Der
  Zertifikatsspeicher des Betriebssystems wird nie gelesen, daher verhält sich
  ein statisches Binärprogramm auf jedem Host gleich.
- *ring* hat keinen Post-Quanten-Schlüsselaustausch; der Modulkommentar hält die
  Entscheidung fest, es zu behalten, um den C-Build von aws-lc im statischen
  musl-Release zu vermeiden.

## Wichtige Aufrufer

- [osv-client](osv-client.md), [nvd-client](nvd-client.md), der KEV-Client
  ([vuln-router](vuln-router.md)) und `db update`
  ([local-database](local-database.md)).
- `scan --sync` in `crates/bomscan-cli/src/main.rs`.
- Der Self-Updater (`default_client` in `crates/bomscan-cli/src/updater.rs`)
  nutzt den blockierenden Builder; siehe [self-update](self-update.md).

## Wie erweitern

- Nie einen `reqwest`-Client direkt bauen; immer von diesen Buildern ausgehen.
- Ein blockierender Client darf nicht auf einem tokio-Worker-Thread gebaut oder
  genutzt werden.
- Die Workspace-`Cargo.toml` hält `reqwest` auf `rustls-no-provider` und
  `self_update` ohne sein Feature `rustls`, damit kein zweiter TLS-Stack in den
  Build gelangt.

## Verwandte Seiten

- [self-update](self-update.md)
- [Kryptografisches Inventar](../../../owasp-asvs/cryptographic-inventory.md)
