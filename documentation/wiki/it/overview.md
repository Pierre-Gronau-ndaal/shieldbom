# Panoramica

## Che cosa fa questo progetto

bomscan è uno scanner di vulnerabilità per SBOM, da riga di comando, per il
software embedded e IoT. Legge un file SPDX 2.3 o CycloneDX da 1.4 a 1.7, cerca
ogni componente in OSV.dev e nella NVD, contrassegna i risultati presenti nel
catalogo CISA Known Exploited Vulnerabilities, verifica le licenze e scrive un
rapporto in formato tabella, JSON, SARIF, HTML o EU CRA. Il codice di uscita è
pensato per le pipeline di CI. bomscan è un fork di ShieldBOM (vedere le
descrizioni dei pacchetti in `crates/*/Cargo.toml`).

La regola centrale del progetto: un risultato che non è stato possibile
verificare per intero non viene mai mostrato come pulito (vedere
[scan-completeness](concepts/scan-completeness.md)).

## L'architettura in breve

Un'analisi, in ordine (`commands::scan` in `crates/bomscan-cli/src/main.rs`):

1. [parser](entities/parser.md) trasforma il file in un elenco di valori
   `Component` ([data-model](entities/data-model.md)).
2. [vuln-router](entities/vuln-router.md) invia ogni componente a
   [osv-client](entities/osv-client.md), a [nvd-client](entities/nvd-client.md)
   o a entrambi, unisce i risultati e aggiunge lo stato KEV. Con `--offline`
   risponde invece [local-database](entities/local-database.md) (vedere
   [offline-mode](concepts/offline-mode.md)).
3. La verifica delle licenze viene eseguita sugli stessi componenti.
4. [report](entities/report.md) genera l'`AnalysisReport`; il codice di uscita
   proviene da `AnalysisReport::exit_code`.

Parti trasversali:

- [http-tls](entities/http-tls.md): ogni client in uscita usa rustls con *ring*
  e i certificati radice di Mozilla inclusi nel binario.
- [capfs](entities/capfs.md): ogni scrittura di file passa per una capability di
  directory di `cap_std`.
- [version](entities/version.md): analisi delle versioni e verifica degli
  intervalli per la corrispondenza.
- [self-update](entities/self-update.md): `--check-update` e `--self-update`
  verso l'host delle release su GitLab.
- [server](entities/server.md): un'API facoltativa che conserva i risultati
  delle analisi caricati (`scan --sync`).

I tre crate: `bomscan-core` (libreria), `bomscan-cli` (pacchetto `bomscan`,
binario e libreria `bomscan_cli`) e `bomscan-server` (non pubblicato). Vedere
[codemap](codemap.md).

## Da dove cominciare

- Per usare bomscan: [LEGGIMI.md](../../../LEGGIMI.md),
  [AVVIO-RAPIDO.md](../../../AVVIO-RAPIDO.md) e la
  [Guida per l'utente](../../User_Guide.it.md).
- Per eseguirlo in produzione o in un ambiente isolato dalla rete: la
  [Guida per l'amministratore](../../Administrator_Guide.it.md).
- Per modificare il codice: la
  [Guida per gli sviluppatori](../../Developer_Guide.it.md),
  [CONTRIBUTING.md](../../../CONTRIBUTING.md), poi [codemap](codemap.md) e
  [testing-strategy](concepts/testing-strategy.md).
- Per le decisioni di architettura:
  [arc42](../../arc42/en/01-introduction-and-goals.md) e il
  [modello delle minacce](../../threat-model/stride.md).
- Per opzioni e formati: [REFERENCE.md](../../../REFERENCE.md); per i problemi:
  la [Guida alla risoluzione dei problemi](../../Troubleshooting_Guide.it.md).
