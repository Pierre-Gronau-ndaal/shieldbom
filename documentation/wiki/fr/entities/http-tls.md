---
title: Clients HTTP et politique TLS
type: entity
paths:
  - crates/bomscan-core/src/http.rs
status: current
verified_commit: 07aacbb
created: 2026-12-19
updated: 2026-12-19
tags: [http, tls, rustls, ring]
---

Un seul endroit construit chaque client HTTP sortant, avec une seule politique
TLS.

## Emplacement

`crates/bomscan-core/src/http.rs`.

## Fonctionnement

- `client_builder()` renvoie un `reqwest::ClientBuilder` asynchrone ;
  `blocking_client_builder()` renvoie la variante bloquante. Les appelants
  ajoutent les délais, les en-têtes et l'agent utilisateur.
- TLS utilise `rustls` avec le fournisseur cryptographique *ring*, installé une
  fois par processus (`install_ring_provider`). Si un autre fournisseur a été
  installé avant, il est conservé.
- Seules les racines Mozilla intégrées au binaire (`webpki-root-certs`) sont
  reconnues (`tls_certs_only`). Le magasin de confiance du système
  d'exploitation n'est jamais lu, si bien qu'un binaire statique se comporte de
  la même façon sur chaque hôte.
- *ring* n'a pas d'échange de clés post-quantique ; le commentaire du module
  consigne la décision de le conserver pour éviter la compilation C d'aws-lc
  dans la version statique musl.

## Principaux appelants

- [osv-client](osv-client.md), [nvd-client](nvd-client.md), le client KEV
  ([vuln-router](vuln-router.md)) et `db update`
  ([local-database](local-database.md)).
- `scan --sync` dans `crates/bomscan-cli/src/main.rs`.
- Le programme de mise à jour (`default_client` dans
  `crates/bomscan-cli/src/updater.rs`) utilise le constructeur bloquant ; voir
  [self-update](self-update.md).

## Comment étendre

- Ne jamais construire un client `reqwest` directement ; partir de ces
  constructeurs.
- Un client bloquant ne doit pas être construit ni utilisé sur un thread de
  travail tokio.
- Le `Cargo.toml` du workspace garde `reqwest` sur `rustls-no-provider` et
  `self_update` sans sa fonctionnalité `rustls`, pour qu'aucune seconde pile TLS
  n'entre dans la compilation.

## Voir aussi

- [self-update](self-update.md)
- [Inventaire cryptographique](../../../owasp-asvs/cryptographic-inventory.md)
