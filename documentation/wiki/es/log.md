# Registro de actividad

## 2026-12-19: actualización a f5af823

- Rango de commits: 07aacbb..f5af823.
- `scan --offline --db PATH` lee ahora PATH (antes se analizaba y se ignoraba).
- Actualizadas: [cli](entities/cli.md) (flujo de análisis, TODO resuelto) y
  [offline-mode](concepts/offline-mode.md); `verified_commit` es f5af823 en
  ambas.

## 2026-12-19: arranque

- Se crearon 16 páginas (13 entidades, 3 conceptos) y las páginas de gestión
  `codemap.md`, `overview.md`, `glossary.md`, `index.md` y `log.md`.
- Commit analizado: 07aacbb (rama `claude/fix-deep-testing`).
- Decisión de idiomas: cinco idiomas (en, de, fr, es, it), porque todos los
  documentos de este repositorio dirigidos al usuario se publican en esos cinco.
  El inglés (`documentation/wiki/en/`) es la versión canónica; los demás árboles
  se traducen a partir de él.
- Enlaces: enlaces Markdown relativos en lugar de `[[wikilinks]]`, para que las
  páginas funcionen en GitLab y GitHub y en las versiones ofimáticas. El texto
  del enlace conserva el identificador de la página.
- Sin emoji, como en los documentos del repositorio escritos para personas.
- Títulos de página: las páginas de entidades y de conceptos llevan el título
  solo en el campo `title` del frontmatter, sin repetir un encabezado
  `# Título`, porque rumdl y markdownlint (MD025) cuentan el título del
  frontmatter como el encabezado de nivel superior. Pandoc usa ese mismo campo
  como título del documento en las versiones ofimáticas.
- Todavía sin página propia: `crates/bomscan-core/src/license/mod.rs` (descrito
  en [parser](entities/parser.md)), los scripts de publicación en `release/` y
  los avisos CSAF en `csaf/`.
