# Registro delle attività

## 2026-12-19: aggiornamento a f5af823

- Intervallo di commit: 07aacbb..f5af823.
- `scan --offline --db PATH` ora legge PATH (prima veniva analizzato e
  ignorato).
- Aggiornate: [cli](entities/cli.md) (flusso della scansione, TODO risolto) e
  [offline-mode](concepts/offline-mode.md); `verified_commit` è f5af823 in
  entrambe.

## 2026-12-19: creazione iniziale

- Create 16 pagine (13 entità, 3 concetti) e le pagine di gestione `codemap.md`,
  `overview.md`, `glossary.md`, `index.md` e `log.md`.
- Commit analizzato: 07aacbb (branch `claude/fix-deep-testing`).
- Decisione sulle lingue: cinque lingue (en, de, fr, es, it), perché ogni
  documento per gli utenti di questo repository esiste in queste cinque lingue.
  L'inglese (`documentation/wiki/en/`) è la versione di riferimento; gli altri
  alberi sono tradotti da essa.
- Collegamenti: collegamenti Markdown relativi invece di `[[wikilinks]]`, così
  che le pagine funzionino su GitLab, su GitHub e nei formati office. Il testo
  del collegamento mantiene lo slug della pagina.
- Nessuna emoji, come nei documenti per le persone di questo repository.
- Titoli delle pagine: le pagine delle entità e dei concetti hanno il titolo
  solo nel campo `title` del frontmatter, senza un'intestazione `# Titolo`
  ripetuta, perché rumdl e markdownlint (MD025) contano il titolo del
  frontmatter come intestazione di primo livello. Pandoc usa lo stesso campo
  come titolo del documento nei formati office.
- Non ancora coperti da una pagina propria:
  `crates/bomscan-core/src/license/mod.rs` (descritto in
  [parser](entities/parser.md)), gli script di release in `release/` e gli
  avvisi CSAF in `csaf/`.
