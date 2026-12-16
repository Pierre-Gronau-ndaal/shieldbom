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
- External URLs: 198 distinct URLs, all checked and all reachable.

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
- `cwe.mitre.org`, `gnu.org` and `csrc.nist.gov` sometimes reset or refuse
  connections when many requests arrive in parallel. A reset is a transient
  error; check the URL again before you report it as broken.

## Retried URLs

The final run (output below) and a verbose run directly after it reported five
transient errors between them. Each URL was checked again with curl and answered
HTTP 200:

| URL                                                                           | Error                   | Retry |
| ----------------------------------------------------------------------------- | ----------------------- | ----- |
| `https://www.gnu.org/software/grep/manual/grep.html`                          | connection reset        | 200   |
| `https://www.gnu.org/software/coreutils/manual/html_node/ls-invocation.html`  | connection timeout      | 200   |
| `https://www.gnu.org/software/coreutils/manual/html_node/sha2-utilities.html` | connection timeout      | 200   |
| `https://csrc.nist.gov/pubs/fips/180-4/upd1/final`                            | 503 Service Unavailable | 200   |
| `https://csrc.nist.gov/pubs/ir/7695/final`                                    | 503 Service Unavailable | 200   |

## Output

```text
Start checking at 2026-12-16 08:17:50+002

URL        `https://www.gnu.org/software/grep/manual/grep.html'
Name       `GNU\ngrep manual'
Parent URL file:///private/tmp/claude-501/s/029021939626/scratchpad/lc/documentation/Troubleshooting_Guide.html, line 1287, col 5
Real URL   https://www.gnu.org/software/grep/manual/grep.html
Check time 16.058 seconds
Result     Error: ConnectionError: ('Connection aborted.', ConnectionResetError(54, 'Connection reset by peer'))

URL        `https://www.gnu.org/software/coreutils/manual/html_node/ls-invocation.html'
Name       `GNU\ncoreutils: ls invocation'
Parent URL file:///private/tmp/claude-501/s/029021939626/scratchpad/lc/documentation/Troubleshooting_Guide.html, line 1284, col 5
Real URL   https://www.gnu.org/software/coreutils/manual/html_node/ls-invocation.html
Check time 37.683 seconds
Result     Error: ConnectTimeout: HTTPSConnectionPool(host='www.gnu.org', port=443): Max retries exceeded with url: /software/coreutils/manual/html_node/ls-invocation.html (Caused by ConnectTimeoutError(<HTTPSConnection(host='www.gnu.org', port=443) at 0x110...

URL        `https://www.gnu.org/software/coreutils/manual/html_node/sha2-utilities.html'
Name       `GNU\ncoreutils: sha2 utilities (sha256sum)'
Parent URL file:///private/tmp/claude-501/s/029021939626/scratchpad/lc/documentation/Troubleshooting_Guide.html, line 1281, col 5
Real URL   https://www.gnu.org/software/coreutils/manual/html_node/sha2-utilities.html
Check time 38.309 seconds
Result     Error: ConnectTimeout: HTTPSConnectionPool(host='www.gnu.org', port=443): Max retries exceeded with url: /software/coreutils/manual/html_node/sha2-utilities.html (Caused by ConnectTimeoutError(<HTTPSConnection(host='www.gnu.org', port=443) at 0x10...

Statistics:
Downloaded: 3.14MB.
Content types: 15 image, 272 text, 0 video, 0 audio, 140 application, 0 mail and 3 other.
URL lengths: min=16, max=138, avg=72.

That's it. 430 links in 449 URLs checked. 0 warnings found (30 ignored or duplicates not printed). 3 errors found.
Stopped checking at 2026-12-16 08:18:55+002 (1 minute, 4 seconds)
```
