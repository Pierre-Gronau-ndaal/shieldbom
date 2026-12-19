# Aktivitätsprotokoll

## 2026-12-19: Aktualisierung auf f5af823

- Commit-Bereich: 07aacbb..f5af823.
- `scan --offline --db PATH` liest jetzt PATH (wurde geparst und ignoriert).
- Aktualisiert: [cli](entities/cli.md) (Scan-Ablauf, TODO erledigt) und
  [offline-mode](concepts/offline-mode.md); `verified_commit` ist auf beiden
  f5af823.

## 2026-12-19: Erstaufbau

- 16 Seiten (13 Entitäten, 3 Konzepte) und die Verwaltungsseiten `codemap.md`,
  `overview.md`, `glossary.md`, `index.md` und `log.md` angelegt.
- Gescannter Commit: 07aacbb (Branch `claude/fix-deep-testing`).
- Sprachentscheidung: fünf Sprachen (en, de, fr, es, it), weil jedes
  nutzerseitige Dokument dieses Repositorys in diesen fünf Sprachen erscheint.
  Englisch (`documentation/wiki/en/`) ist maßgeblich; die anderen Bäume sind
  daraus übersetzt.
- Links: relative Markdown-Links statt `[[wikilinks]]`, damit die Seiten auf
  GitLab und GitHub sowie in den Office-Ausgaben funktionieren. Der Linktext
  behält den Slug der Seite.
- Keine Emoji, wie in den Dokumenten des Repositorys für Menschen.
- Seitentitel: Entitäts- und Konzeptseiten tragen den Titel nur im
  Frontmatter-Feld `title`, ohne wiederholte Überschrift `# Titel`, weil rumdl
  und markdownlint (MD025) den Frontmatter-Titel als Überschrift der obersten
  Ebene zählen. Pandoc nutzt dasselbe Feld als Dokumenttitel in den
  Office-Ausgaben.
- Noch ohne eigene Seite: `crates/bomscan-core/src/license/mod.rs` (beschrieben
  in [parser](entities/parser.md)), die Release-Skripte in `release/` und die
  CSAF-Advisories in `csaf/`.
