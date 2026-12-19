---
title: Selbstaktualisierung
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

`bomscan --check-update` und `bomscan --self-update`: ein neueres Release vom
GitLab-Release-Host finden, herunterladen, prüfen und installieren.

## Wo

`crates/bomscan-cli/src/updater.rs`, aufgerufen von `run_update` in
`crates/bomscan-cli/src/main.rs`.

## Was es tut

- Release-Host: `https://gitlab.com`, Projekt `vPierre/ndaal_public_bomscan`
  (`DEFAULT_HOST`, `REPO_OWNER`, `REPO_NAME`).
- `check()` meldet, ob es ein neueres stabiles Release gibt. `perform(disabled)`
  lädt das Asset für das laufende Ziel herunter, prüft seinen SHA-256 gegen
  `bomscan-<version>-SHA256SUMS.txt` desselben Releases und ersetzt die
  ausführbare Datei.
- Geprüft wird gegen ein Prüfsummenmanifest, nicht gegen eine Signatur. Die
  Moduldokumentation nennt diese Grenze: Wer das Binärprogramm an der Quelle
  umschreiben kann, kann auch das Manifest umschreiben.
- Asset-Namen: `bomscan-<version>-<triple>`, unter Windows mit `.exe`
  (`asset_name`). `KNOWN_TARGETS` listet die sechs Release-Triples.
- Grenzen: Download höchstens 64 MiB, Prüfsummendatei höchstens 64 KiB,
  höchstens 5 Weiterleitungen und nur auf `https` (`redirect_allowed`), 30
  Sekunden je Anfrage und 300 Sekunden je Download.
- Der HTTP-Client ist `bomscan_core::http::blocking_client_builder` (siehe
  [http-tls](http-tls.md)). `check` und `perform` laufen auf einem eigenen
  OS-Thread (`on_own_thread`), weil `reqwest::blocking` innerhalb der
  tokio-Laufzeit von `main` eine Panik auslöst.
- `--no-self-update` oder ein wahrer Wert in `BOMSCAN_NO_SELF_UPDATE` (`1`,
  `true`, `yes`, `on`) verweigert `--self-update`.

### Exit-Codes

| Code | Konstante                 | Bedeutung                                               |
| ---- | ------------------------- | ------------------------------------------------------- |
| 0    | `EXIT_OK`                 | Aktuell, aktualisiert oder Host nicht erreichbar.       |
| 1    | `EXIT_UPDATE_FAILED`      | `--self-update` gescheitert; Binärprogramm unverändert. |
| 3    | `EXIT_DISABLED_BY_POLICY` | `--self-update` durch Richtlinie verweigert.            |
| 10   | `EXIT_UPDATE_AVAILABLE`   | `--check-update` hat ein neueres Release gefunden.      |

## Wie erweitern

- Reine Funktionen (`asset_name`, `sums_asset_name`, `is_newer`, `pick_latest`,
  `parse_sha256sums`, `env_flag_on`, `self_update_disabled`, `redirect_allowed`)
  tragen Unit-Tests und Proptest-Invarianten.
- `check_with` und `perform_with` nehmen einen `HttpClient`; die Tests in
  `tests/updater_transport.rs` übergeben einen vorbereiteten Transport, ohne
  Netzwerk.
- `tests/updater_live.rs` läuft gegen den echten Host und ist standardmäßig
  ignoriert.
- `tests/self_update_is_mandatory.rs` kompiliert nicht mehr, wenn `self_update`
  optional wird; das Modul darf nie hinter ein Cargo-Feature wandern.

## Verwandte Seiten

- [cli](cli.md)
- [http-tls](http-tls.md)
- [Administratorhandbuch](../../../Administrator_Guide.de.md)
