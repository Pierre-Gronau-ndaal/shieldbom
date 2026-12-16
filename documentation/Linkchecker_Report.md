# Link check report

This report records the link check of all repository documentation. Every
internal link and every external URL was checked with LinkChecker. Rerun the
check and refresh this report whenever a link changes.

## Result

- Result: **0 broken links**.
- Date: 2026-12-16.
- Tool: LinkChecker 10.6.0.
- Scope: every Markdown file in the repository (75 documents), including the
  README and quickstart mirrors, all guides and their translations, arc42, the
  threat model and the OWASP ASVS documents.
- External URLs: 180 distinct URLs, all checked and all reachable.

## Method

LinkChecker does not read links inside Markdown files. The check therefore runs
on an HTML rendering of the tree:

1. Render every Markdown file to HTML with pandoc, in a copy of the repository
   tree. A pandoc Lua filter rewrites relative `.md` links to `.html`.
2. Write an index page that links every rendered document.
3. Run LinkChecker on the index page with external checking switched on.

```bash
linkchecker --check-extern --no-warnings --no-status -r 3 -t 16 \
  --timeout 30 -o text index.html
```

## Notes

- crates.io returns HTTP 404 to clients that do not run JavaScript, also for
  crates that exist. The documentation therefore links crates on docs.rs.
- cwe.mitre.org sometimes resets connections when many requests arrive in
  parallel. A reset is a transient error; check the URL again before you report
  it as broken.

## Output

```text
Start checking at 2026-12-16 06:38:15+002

Statistics:
Downloaded: 3.11MB.
Content types: 15 image, 261 text, 0 video, 0 audio, 65 application, 0 mail and 0 other.
URL lengths: min=16, max=140, avg=69.

That's it. 341 links in 357 URLs checked. 0 warnings found (22 ignored or duplicates not printed). 0 errors found.
Stopped checking at 2026-12-16 06:39:13+002 (57 seconds)
```
