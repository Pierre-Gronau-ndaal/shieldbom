# Journal d'activité

## 2026-12-19 : actualisation vers f5af823

- Plage de commits : 07aacbb..f5af823.
- `scan --offline --db PATH` lit désormais PATH (était analysé puis ignoré).
- Mis à jour : [cli](entities/cli.md) (déroulement de l'analyse, TODO résolu) et
  [offline-mode](concepts/offline-mode.md) ; `verified_commit` vaut f5af823 sur
  les deux.

## 2026-12-19 : amorçage

- Création de 16 pages (13 entités, 3 concepts) et des pages de suivi
  `codemap.md`, `overview.md`, `glossary.md`, `index.md` et `log.md`.
- Commit analysé : 07aacbb (branche `claude/fix-deep-testing`).
- Choix des langues : cinq langues (en, de, fr, es, it), car chaque document
  destiné aux utilisateurs de ce dépôt est publié dans ces cinq langues.
  L'anglais (`documentation/wiki/en/`) fait référence ; les autres arborescences
  en sont traduites.
- Liens : des liens Markdown relatifs au lieu de `[[wikilinks]]`, pour que les
  pages fonctionnent sur GitLab et GitHub et dans les rendus bureautiques. Le
  texte du lien conserve le nom court de la page.
- Pas d'emoji, comme dans les documents du dépôt destinés aux personnes.
- Titres des pages : les pages d'entité et de concept portent le titre
  uniquement dans le champ `title` des métadonnées, sans titre `# Title` répété,
  car rumdl et markdownlint (MD025) comptent le titre des métadonnées comme
  titre de premier niveau. Pandoc utilise le même champ comme titre du document
  dans les rendus bureautiques.
- Pas encore couverts par une page propre :
  `crates/bomscan-core/src/license/mod.rs` (décrit dans
  [parser](entities/parser.md)), les scripts de publication de `release/` et les
  avis CSAF de `csaf/`.
