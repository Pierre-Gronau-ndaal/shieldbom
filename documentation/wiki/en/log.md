# Activity log

## 2026-12-19: bootstrap

- Created 16 pages (13 entities, 3 concepts) and the bookkeeping pages
  `codemap.md`, `overview.md`, `glossary.md`, `index.md` and `log.md`.
- Commit scanned: 07aacbb (branch `claude/fix-deep-testing`).
- Language decision: five languages (en, de, fr, es, it), because every
  user-facing document of this repository ships in those five. English
  (`documentation/wiki/en/`) is canonical; the other trees are translated from
  it.
- Links: relative Markdown links instead of `[[wikilinks]]`, so the pages work
  on GitLab and GitHub and in the office renders. The link text keeps the page
  slug.
- No emoji, following the repository's human documents.
- Page titles: entity and concept pages carry the title only in the `title`
  frontmatter field, without a repeated `# Title` heading, because rumdl and
  markdownlint (MD025) count the frontmatter title as the top-level heading.
  Pandoc uses the same field as the document title in the office renders.
- Open TODO: `scan --db` is declared in `crates/bomscan-cli/src/cli.rs` but not
  read in `crates/bomscan-cli/src/main.rs`; see [cli](entities/cli.md).
- Not covered by its own page yet: `crates/bomscan-core/src/license/mod.rs`
  (described in [parser](entities/parser.md)), the release scripts in
  `release/`, and the CSAF advisories in `csaf/`.
