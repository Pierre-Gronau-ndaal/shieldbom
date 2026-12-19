---
title: Client HTTP e politica TLS
type: entity
paths:
  - crates/bomscan-core/src/http.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [http, tls, rustls, ring]
---

Un solo punto costruisce ogni client HTTP in uscita, con una sola politica TLS.

## Dove

`crates/bomscan-core/src/http.rs`.

## Che cosa fa

- `client_builder()` restituisce un `reqwest::ClientBuilder` asincrono;
  `blocking_client_builder()` restituisce la variante bloccante. I chiamanti
  aggiungono timeout, intestazioni e lo user agent.
- TLS usa `rustls` con il provider crittografico *ring*, installato una sola
  volta per processo (`install_ring_provider`). Se un altro provider è stato
  installato prima, resta quello.
- Sono considerati affidabili solo i certificati radice di Mozilla inclusi nel
  binario (`webpki-root-certs`) (`tls_certs_only`). L'archivio dei certificati
  del sistema operativo non viene mai letto, quindi un binario statico si
  comporta allo stesso modo su ogni host.
- *ring* non ha uno scambio di chiavi post-quantistico; il commento del modulo
  registra la decisione di mantenerlo per evitare la compilazione C di aws-lc
  nella release statica musl.

## Chiamanti principali

- [osv-client](osv-client.md), [nvd-client](nvd-client.md), il client KEV
  ([vuln-router](vuln-router.md)) e `db update`
  ([local-database](local-database.md)).
- `scan --sync` in `crates/bomscan-cli/src/main.rs`.
- L'aggiornamento automatico (`default_client` in
  `crates/bomscan-cli/src/updater.rs`) usa il builder bloccante; vedere
  [self-update](self-update.md).

## Come estenderlo

- Non costruire mai un client `reqwest` direttamente; partire da questi builder.
- Un client bloccante non deve essere costruito né usato su un thread worker di
  tokio.
- Il `Cargo.toml` del workspace mantiene `reqwest` su `rustls-no-provider` e
  `self_update` senza la sua feature `rustls`, così che nella build non entri un
  secondo stack TLS.

## Correlati

- [self-update](self-update.md)
- [Inventario crittografico](../../../owasp-asvs/cryptographic-inventory.md)
