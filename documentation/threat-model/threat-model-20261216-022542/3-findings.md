# Security Findings

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.

## Tier 1 — Direct Exposure (No Prerequisites)

### FIND-01: Open registration without email verification or rate limit

| Attribute                  | Value                                                                                                 |
| -------------------------- | ----------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Moderate                                                                                              |
| CVSS 4.0                   | 6.9 (CVSS:4.0/AV:N/AC:L/AT:N/PR:N/UI:N/VC:N/VI:L/VA:L/SC:N/SI:N/SA:N)                                 |
| CWE                        | [CWE-799](https://cwe.mitre.org/data/definitions/799.html): Improper Control of Interaction Frequency |
| OWASP                      | A07:2025 – Authentication Failures                                                                    |
| Exploitation Prerequisites | None                                                                                                  |
| Exploitability Tier        | Tier 1 — Direct Exposure                                                                              |
| Remediation Effort         | Medium                                                                                                |
| Mitigation Type            | Standard Mitigation                                                                                   |
| Component                  | BomscanServer                                                                                         |
| Related Threats            | [T05.S](2-stride-analysis.md#bomscanserver)                                                           |

#### Description

`POST /api/v1/auth/register` is public and returns a working API key for any
string that is not empty and contains `@`. The server does not confirm that the
caller owns the address and does not limit how often a client can register. An
attacker can create an unlimited number of accounts and keys, and can register a
victim's email address first so that the real owner receives
`email already registered`.

#### Evidence

**Prerequisite basis:** the route is in the `public` router without the
`require_api_key` layer (`crates/bomscan-server/src/routes/mod.rs`), and the
listener binds `0.0.0.0:3000` (`crates/bomscan-server/src/main.rs`).

`crates/bomscan-server/src/routes/auth.rs`: the only input check is
`req.email.is_empty() || !req.email.contains('@')`. The repository contains no
rate-limiting middleware; the server crate has no `tower-http` or
`tower_governor` dependency (`crates/bomscan-server/Cargo.toml`).

#### Remediation

Add a per-client rate limit on the registration route, or put the server behind
a reverse proxy that enforces one. Confirm email ownership with a one-time link
before a key becomes active, or disable public registration and issue keys
through an administrative path.

#### Verification

Send more registrations from one address than the configured limit and confirm
HTTP 429. Confirm that a key from an unconfirmed registration gets HTTP 401 on
`/api/v1/scans`.

### FIND-02: Unindexed API key lookup under one global database lock

| Attribute                  | Value                                                                                         |
| -------------------------- | --------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Moderate                                                                                      |
| CVSS 4.0                   | 6.9 (CVSS:4.0/AV:N/AC:L/AT:N/PR:N/UI:N/VC:N/VI:N/VA:L/SC:N/SI:N/SA:N)                         |
| CWE                        | [CWE-400](https://cwe.mitre.org/data/definitions/400.html): Uncontrolled Resource Consumption |
| OWASP                      | A10:2025 – Mishandling of Exceptional Conditions                                              |
| Exploitation Prerequisites | None                                                                                          |
| Exploitability Tier        | Tier 1 — Direct Exposure                                                                      |
| Remediation Effort         | Low                                                                                           |
| Mitigation Type            | Custom Mitigation                                                                             |
| Component                  | BomscanServer                                                                                 |
| Related Threats            | [T05.D](2-stride-analysis.md#bomscanserver)                                                   |

#### Description

Every request to `/api/v1/scans*` that carries any `Bearer` value runs
`SELECT ... FROM api_keys WHERE key_hash = ?1 AND revoked_at IS NULL`. The
schema creates no index on `api_keys.key_hash`, so SQLite scans the whole table.
The query runs while the handler holds the single `Mutex<Connection>` that
serializes all database access, and the blocking SQLite call runs on a Tokio
worker thread. Because registration is free and unlimited (FIND-01), an attacker
can grow the table and then send many requests with random tokens to slow down
every client.

#### Evidence

**Prerequisite basis:** registration is public and the authentication lookup
runs before any key is known to be valid
(`crates/bomscan-server/src/routes/mod.rs`, `require_api_key`).

- `crates/bomscan-server/src/db.rs`, `init`:
  `CREATE TABLE IF NOT EXISTS api_keys` with no `CREATE INDEX` and no `UNIQUE`
  on `key_hash`.
- `crates/bomscan-server/src/main.rs`:
  `AppState { db: Arc<Mutex<Connection>> }`.
- `crates/bomscan-server/src/routes/mod.rs`: `state.db.lock().unwrap()` around
  `verify_api_key`.

#### Remediation

Add `CREATE UNIQUE INDEX IF NOT EXISTS` on `api_keys(key_hash)` and an index on
`scans(account_id, created_at)`. Move SQLite calls to
`tokio::task::spawn_blocking` or use a connection pool. Combine with the rate
limit from FIND-01.

#### Verification

Run `EXPLAIN QUERY PLAN` for the lookup and confirm `SEARCH ... USING INDEX`.
Load-test with many accounts and random Bearer tokens and confirm that latency
for valid clients stays flat.

### FIND-03: No request or audit logging in the server

| Attribute                  | Value                                                                            |
| -------------------------- | -------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Moderate                                                                         |
| CVSS 4.0                   | 6.9 (CVSS:4.0/AV:N/AC:L/AT:N/PR:N/UI:N/VC:N/VI:L/VA:N/SC:N/SI:N/SA:N)            |
| CWE                        | [CWE-778](https://cwe.mitre.org/data/definitions/778.html): Insufficient Logging |
| OWASP                      | A09:2025 – Security Logging & Alerting Failures                                  |
| Exploitation Prerequisites | None                                                                             |
| Exploitability Tier        | Tier 1 — Direct Exposure                                                         |
| Remediation Effort         | Low                                                                              |
| Mitigation Type            | Standard Mitigation                                                              |
| Component                  | BomscanServer                                                                    |
| Related Threats            | [T05.R](2-stride-analysis.md#bomscanserver)                                      |

#### Description

The server initializes `tracing_subscriber` but logs only the startup line.
Registrations, failed authentication attempts, uploads and reads leave no
record. Abuse such as mass registration (FIND-01), key guessing or a flood of
requests (FIND-02) cannot be detected or traced to a source address or account.

#### Evidence

**Prerequisite basis:** all routes are reachable on `0.0.0.0:3000`
(`crates/bomscan-server/src/main.rs`).

`crates/bomscan-server/src/main.rs` contains the only `tracing::info!` call
(`bomscan server listening on {addr}`). The router in
`crates/bomscan-server/src/routes/mod.rs` adds no tracing or logging layer, and
no handler logs.

#### Remediation

Add a request-logging layer (for example `tower_http::trace::TraceLayer`) and
log security events with the account id or key prefix: registration, failed
authentication, upload and read. Do not log raw API keys or report bodies.

#### Verification

Send a failed and a successful authenticated request and confirm two log lines
with timestamp, source address, route, status and key prefix, and no raw key.

### FIND-04: Registration response reveals registered email addresses

| Attribute                  | Value                                                                                       |
| -------------------------- | ------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Low                                                                                         |
| CVSS 4.0                   | 6.9 (CVSS:4.0/AV:N/AC:L/AT:N/PR:N/UI:N/VC:L/VI:N/VA:N/SC:N/SI:N/SA:N)                       |
| CWE                        | [CWE-204](https://cwe.mitre.org/data/definitions/204.html): Observable Response Discrepancy |
| OWASP                      | A07:2025 – Authentication Failures                                                          |
| Exploitation Prerequisites | None                                                                                        |
| Exploitability Tier        | Tier 1 — Direct Exposure                                                                    |
| Remediation Effort         | Low                                                                                         |
| Mitigation Type            | Custom Mitigation                                                                           |
| Component                  | BomscanServer                                                                               |
| Related Threats            | [T05.I](2-stride-analysis.md#bomscanserver)                                                 |

#### Description

When an email address already has an account, registration fails with HTTP 400
and `{"error": "email already registered"}`. For a new address it succeeds.
Anyone can therefore test which email addresses use the service.

#### Evidence

**Prerequisite basis:** the registration route is public
(`crates/bomscan-server/src/routes/mod.rs`).

`crates/bomscan-server/src/routes/auth.rs`:
`ApiError::BadRequest("email already registered".to_string())` after
`SELECT COUNT(*) > 0 FROM accounts WHERE email = ?1`.

#### Remediation

Return the same response for new and existing addresses and deliver the key out
of band (for example by email), or remove public registration.

#### Verification

Register an existing and a new address and confirm identical status codes and
bodies.

### FIND-05: Internal error responses expose database error text

| Attribute                  | Value                                                                                                                    |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| SDL Bugbar Severity        | Low                                                                                                                      |
| CVSS 4.0                   | 6.9 (CVSS:4.0/AV:N/AC:L/AT:N/PR:N/UI:N/VC:L/VI:N/VA:N/SC:N/SI:N/SA:N)                                                    |
| CWE                        | [CWE-209](https://cwe.mitre.org/data/definitions/209.html): Generation of Error Message Containing Sensitive Information |
| OWASP                      | A02:2025 – Security Misconfiguration                                                                                     |
| Exploitation Prerequisites | None                                                                                                                     |
| Exploitability Tier        | Tier 1 — Direct Exposure                                                                                                 |
| Remediation Effort         | Low                                                                                                                      |
| Mitigation Type            | Custom Mitigation                                                                                                        |
| Component                  | BomscanServer                                                                                                            |
| Related Threats            | [T05.I2](2-stride-analysis.md#bomscanserver)                                                                             |

#### Description

`ApiError::Internal` carries the text of the underlying `rusqlite` or
`serde_json` error, and `IntoResponse` sends that text to the client in the
`error` field with HTTP 500. Database errors can reveal table names, SQL
fragments or file system state.

#### Evidence

**Prerequisite basis:** the authentication middleware and the registration
handler can return `ApiError::Internal` before any key check
(`crates/bomscan-server/src/routes/mod.rs`, `routes/auth.rs`).

`crates/bomscan-server/src/errors.rs`: `impl From<rusqlite::Error> for ApiError`
maps to `ApiError::Internal(e.to_string())`, and `into_response` returns
`msg.clone()` in the body.

#### Remediation

Log the detailed error on the server and return a fixed message such as
`internal error` with a correlation id.

#### Verification

Make the database read-only, send a registration, and confirm that the response
body contains no SQLite text while the server log does.

### FIND-06: Existing control: parameterized SQL and request size limits

| Attribute                  | Value                                                                                                                        |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Low                                                                                                                          |
| CVSS 4.0                   | 6.9 (CVSS:4.0/AV:N/AC:L/AT:N/PR:N/UI:N/VC:N/VI:N/VA:L/SC:N/SI:N/SA:N)                                                        |
| CWE                        | [CWE-89](https://cwe.mitre.org/data/definitions/89.html): Improper Neutralization of Special Elements used in an SQL Command |
| OWASP                      | A05:2025 – Injection                                                                                                         |
| Exploitation Prerequisites | None                                                                                                                         |
| Exploitability Tier        | Tier 1 — Direct Exposure                                                                                                     |
| Remediation Effort         | Low                                                                                                                          |
| Mitigation Type            | Existing Control                                                                                                             |
| Component                  | BomscanServer                                                                                                                |
| Related Threats            | [T05.T](2-stride-analysis.md#bomscanserver), [T05.D2](2-stride-analysis.md#bomscanserver)                                    |

#### Description

This finding documents controls that are in place. Every SQL statement in the
server binds values through `rusqlite::params!` placeholders, so email
addresses, scan ids and report fields cannot change the SQL text. Request bodies
are limited by the axum `Json` extractor's default body limit of 2 MiB, and the
list endpoint clamps `limit` to 1..=100 and `offset` to at least 0. The residual
score reflects the remaining load that requests within these limits can cause.

#### Evidence

**Prerequisite basis:** the endpoints are reachable without authentication
(`/api/v1/auth/register`) or with a free key (`/api/v1/scans*`).

- `crates/bomscan-server/src/routes/auth.rs` and `routes/scans.rs`: all queries
  use `?1`-style placeholders.
- `crates/bomscan-server/src/routes/scans.rs`, `page_bounds`, with tests
  `page_bounds_clamps_limit_to_one_through_max` and
  `page_bounds_never_returns_a_negative_offset`.
- No `DefaultBodyLimit` override exists in `crates/bomscan-server/src/`.

#### Remediation

Keep the placeholders and the limits. Add a test that a body over 2 MiB gets
HTTP 413, so a future change to the extractor setup cannot remove the limit
unnoticed.

#### Verification

Send a 3 MiB JSON body to `POST /api/v1/scans` and confirm HTTP 413. Send an
email containing `'` and `--` and confirm that it is stored verbatim.

## Tier 2 — Conditional Risk (Authenticated / Single Prerequisite)

### FIND-07: Plain HTTP listener exposes API keys and reports in transit

| Attribute                  | Value                                                                                                       |
| -------------------------- | ----------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Important                                                                                                   |
| CVSS 4.0                   | 8.3 (CVSS:4.0/AV:N/AC:L/AT:P/PR:N/UI:N/VC:H/VI:L/VA:N/SC:N/SI:N/SA:N)                                       |
| CWE                        | [CWE-319](https://cwe.mitre.org/data/definitions/319.html): Cleartext Transmission of Sensitive Information |
| OWASP                      | A04:2025 – Cryptographic Failures                                                                           |
| Exploitation Prerequisites | Internal Network                                                                                            |
| Exploitability Tier        | Tier 2 — Conditional Risk                                                                                   |
| Remediation Effort         | Medium                                                                                                      |
| Mitigation Type            | Standard Mitigation                                                                                         |
| Component                  | BomscanServer                                                                                               |
| Related Threats            | [T05.S2](2-stride-analysis.md#bomscanserver), [T05.I3](2-stride-analysis.md#bomscanserver)                  |

#### Description

The server accepts only plain HTTP on a hard-coded `0.0.0.0:3000`. The API key
travels in the `Authorization` header of every request and in the body of the
registration response, and uploaded reports contain the complete component
inventory and open vulnerabilities. An attacker on the network path can read
keys and reports and replay keys. The address, port and TLS cannot be
configured.

#### Evidence

**Prerequisite basis:** the attacker needs a position on the network path
between client and server; the listener is `tokio::net::TcpListener::bind` on
`0.0.0.0:3000` with `axum::serve`, without TLS
(`crates/bomscan-server/src/main.rs`).

The server crate has no TLS dependency (`crates/bomscan-server/Cargo.toml`). The
CLI sends the key as `Authorization: Bearer` to whatever `--server` URL is set
(`crates/bomscan-cli/src/main.rs`, `sync_to_server`).

#### Remediation

Terminate TLS in front of the server (reverse proxy) and bind the server to
`127.0.0.1`, or add TLS to the server itself. Make the bind address
configurable. In the CLI, refuse `http://` server URLs except for loopback
addresses.

#### Verification

Confirm that the service answers only over HTTPS from outside the host, that
port 3000 is not reachable externally, and that
`bomscan scan --sync --server http://example.invalid` is refused.

### FIND-08: No per-account limit on stored scans

| Attribute                  | Value                                                                                                            |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Moderate                                                                                                         |
| CVSS 4.0                   | 7.1 (CVSS:4.0/AV:N/AC:L/AT:N/PR:L/UI:N/VC:N/VI:N/VA:H/SC:N/SI:N/SA:N)                                            |
| CWE                        | [CWE-770](https://cwe.mitre.org/data/definitions/770.html): Allocation of Resources Without Limits or Throttling |
| OWASP                      | A06:2025 – Insecure Design                                                                                       |
| Exploitation Prerequisites | Authenticated User                                                                                               |
| Exploitability Tier        | Tier 2 — Conditional Risk                                                                                        |
| Remediation Effort         | Medium                                                                                                           |
| Mitigation Type            | Custom Mitigation                                                                                                |
| Component                  | BomscanServer                                                                                                    |
| Related Threats            | [T05.D3](2-stride-analysis.md#bomscanserver)                                                                     |

#### Description

`POST /api/v1/scans` stores each report of up to 2 MiB as a new row, with no
count, size or rate limit per account. Because registration is free (FIND-01),
the authentication prerequisite costs an attacker nothing. Repeated uploads fill
the disk that holds `bomscan-server.db`, after which all writes fail.

#### Evidence

**Prerequisite basis:** the route is behind `require_api_key`
(`crates/bomscan-server/src/routes/mod.rs`); any registered key passes.

`crates/bomscan-server/src/routes/scans.rs`, `create`: unconditional
`INSERT INTO scans (...)` with `report_json`; the schema has no plan-based limit
even though `accounts.plan` exists (`crates/bomscan-server/src/db.rs`).

#### Remediation

Enforce a per-account quota (number of scans and total bytes) based on
`accounts.plan`, add a per-key request rate limit, and monitor free disk space.

#### Verification

Upload scans beyond the quota and confirm a 4xx response and no new row.

### FIND-09: API keys cannot be revoked or rotated

| Attribute                  | Value                                                                                       |
| -------------------------- | ------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Moderate                                                                                    |
| CVSS 4.0                   | 6.0 (CVSS:4.0/AV:N/AC:L/AT:P/PR:L/UI:N/VC:H/VI:L/VA:N/SC:N/SI:N/SA:N)                       |
| CWE                        | [CWE-613](https://cwe.mitre.org/data/definitions/613.html): Insufficient Session Expiration |
| OWASP                      | A07:2025 – Authentication Failures                                                          |
| Exploitation Prerequisites | Authenticated User                                                                          |
| Exploitability Tier        | Tier 2 — Conditional Risk                                                                   |
| Remediation Effort         | Medium                                                                                      |
| Mitigation Type            | Custom Mitigation                                                                           |
| Component                  | BomscanServer                                                                               |
| Related Threats            | [T05.S3](2-stride-analysis.md#bomscanserver)                                                |

#### Description

The `api_keys` table has a `revoked_at` column and the lookup accepts only rows
where it is `NULL`, but no endpoint or code path ever sets it. Keys have no
expiry and an account cannot create a second key. A key that leaks through a CI
log, a plain HTTP connection (FIND-07) or a process listing (FIND-16) gives
permanent read and write access to that account's scans.

#### Evidence

**Prerequisite basis:** the attacker holds a valid key, which makes them an
authenticated user of that account (`require_api_key`,
`crates/bomscan-server/src/routes/mod.rs`).

`revoked_at` appears only in the schema and in the `SELECT` of `verify_api_key`
(`crates/bomscan-server/src/db.rs`); the router defines no revocation or
rotation route (`crates/bomscan-server/src/routes/mod.rs`).

#### Remediation

Add authenticated endpoints to create a new key and to revoke a key (setting
`revoked_at`), and an optional expiry date per key.

#### Verification

Revoke a key and confirm that the next request with it gets HTTP 401.

### FIND-10: Server stores client-supplied scan counters without checking

| Attribute                  | Value                                                                                                      |
| -------------------------- | ---------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Low                                                                                                        |
| CVSS 4.0                   | 5.3 (CVSS:4.0/AV:N/AC:L/AT:N/PR:L/UI:N/VC:N/VI:L/VA:N/SC:N/SI:N/SA:N)                                      |
| CWE                        | [CWE-345](https://cwe.mitre.org/data/definitions/345.html): Insufficient Verification of Data Authenticity |
| OWASP                      | A08:2025 – Software or Data Integrity Failures                                                             |
| Exploitation Prerequisites | Authenticated User                                                                                         |
| Exploitability Tier        | Tier 2 — Conditional Risk                                                                                  |
| Remediation Effort         | Medium                                                                                                     |
| Mitigation Type            | Custom Mitigation                                                                                          |
| Component                  | BomscanServer                                                                                              |
| Related Threats            | [T05.A](2-stride-analysis.md#bomscanserver)                                                                |

#### Description

The server deserializes the uploaded `AnalysisReport` and copies `report.stats`
(components, vulnerabilities, severity counts, license issues) into the `scans`
row as sent. It does not recompute the counters from the report content or
record which client version produced it. Anyone who holds the key of a shared
team account can store a report that shows a clean result.

#### Evidence

**Prerequisite basis:** the route is behind `require_api_key`
(`crates/bomscan-server/src/routes/mod.rs`).

`crates/bomscan-server/src/routes/scans.rs`, `create`:
`report.stats.critical as i64` and the other counters are bound directly into
the `INSERT`.

#### Remediation

Recompute the counters from `report.vulnerabilities` on the server, or mark
stored scans as client-asserted in every view that shows them.

#### Verification

Upload a report whose `stats.critical` is 0 while it lists a critical
vulnerability and confirm that the stored counter is 1.

### FIND-11: Existing control: scan reads are scoped to the owning account

| Attribute                  | Value                                                                                                        |
| -------------------------- | ------------------------------------------------------------------------------------------------------------ |
| SDL Bugbar Severity        | Low                                                                                                          |
| CVSS 4.0                   | 5.3 (CVSS:4.0/AV:N/AC:L/AT:N/PR:L/UI:N/VC:L/VI:N/VA:N/SC:N/SI:N/SA:N)                                        |
| CWE                        | [CWE-639](https://cwe.mitre.org/data/definitions/639.html): Authorization Bypass Through User-Controlled Key |
| OWASP                      | A01:2025 – Broken Access Control                                                                             |
| Exploitation Prerequisites | Authenticated User                                                                                           |
| Exploitability Tier        | Tier 2 — Conditional Risk                                                                                    |
| Remediation Effort         | Low                                                                                                          |
| Mitigation Type            | Existing Control                                                                                             |
| Component                  | BomscanServer                                                                                                |
| Related Threats            | [T05.E](2-stride-analysis.md#bomscanserver)                                                                  |

#### Description

This finding documents a control that is in place. `GET /api/v1/scans/{id}`
selects `WHERE id = ?1 AND account_id = ?2`, and the list endpoint filters
`WHERE account_id = ?1`, with the account id taken from the authenticated key,
not from the request. Scan ids are random UUID v4 values. A user of one account
therefore cannot read another account's scans. The residual score covers the
existence check: an unknown id and a foreign id both return HTTP 404.

#### Evidence

**Prerequisite basis:** both routes are behind `require_api_key`, which inserts
`AccountId` into the request extensions
(`crates/bomscan-server/src/routes/mod.rs`).

`crates/bomscan-server/src/routes/scans.rs`: `get_by_id` and `list` queries;
`create` uses `Uuid::new_v4()`.

#### Remediation

Keep the account filter in every future query on `scans`, and add an integration
test that reads a scan with a second account's key.

#### Verification

Create a scan with account A and request it with account B's key; confirm HTTP
404\.

## Tier 3 — Defense-in-Depth (Prior Compromise / Host Access)

### FIND-12: Mutable action tags with a workflow-wide write token

| Attribute                  | Value                                                                                                                |
| -------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Important                                                                                                            |
| CVSS 4.0                   | 8.9 (CVSS:4.0/AV:N/AC:H/AT:P/PR:N/UI:N/VC:N/VI:H/VA:N/SC:N/SI:H/SA:N)                                                |
| CWE                        | [CWE-829](https://cwe.mitre.org/data/definitions/829.html): Inclusion of Functionality from Untrusted Control Sphere |
| OWASP                      | A03:2025 – Software Supply Chain Failures                                                                            |
| Exploitation Prerequisites | GitHubAction Compromise                                                                                              |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                                            |
| Remediation Effort         | Low                                                                                                                  |
| Mitigation Type            | Standard Mitigation                                                                                                  |
| Component                  | ReleaseWorkflow                                                                                                      |
| Related Threats            | [T07.T2](2-stride-analysis.md#releaseworkflow), [T07.E](2-stride-analysis.md#releaseworkflow)                        |

#### Description

`release.yml` references third-party actions by tags that their owners can move
(`@v4`, `@v2`, `@stable`) and grants `contents: write` at workflow level, so
every build job gets a token that can create and change releases. The `cross`
build step installs the latest `cross` from crates.io. If one of these upstream
sources is compromised, its code runs with that token and can publish a modified
binary to every user.

#### Evidence

**Prerequisite basis:** exploitation needs a compromise of a third-party action
or build tool; the workflow runs only on a `v*` tag push
(`.github/workflows/release.yml`, `on.push.tags`).

`.github/workflows/release.yml`: top-level `permissions: contents: write`;
`uses: actions/checkout@v4`, `dtolnay/rust-toolchain@stable`,
`Swatinem/rust-cache@v2`, `actions/upload-artifact@v4`,
`actions/download-artifact@v4`, `softprops/action-gh-release@v2`;
`run: cargo install cross --locked`.

#### Remediation

Pin every action to a full commit SHA (with the tag as a comment), set
`permissions: contents: read` at workflow level and grant `contents: write` only
to the `release` job, and pin `cross` with `--version`.

#### Verification

Confirm that every `uses:` line in `release.yml` ends with a 40-character SHA
and that only the `release` job has `contents: write`.

### FIND-13: Release archives are published without checksums or signatures

| Attribute                  | Value                                                                                                |
| -------------------------- | ---------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Important                                                                                            |
| CVSS 4.0                   | 7.5 (CVSS:4.0/AV:N/AC:H/AT:P/PR:N/UI:A/VC:H/VI:H/VA:H/SC:N/SI:N/SA:N)                                |
| CWE                        | [CWE-494](https://cwe.mitre.org/data/definitions/494.html): Download of Code Without Integrity Check |
| OWASP                      | A08:2025 – Software or Data Integrity Failures                                                       |
| Exploitation Prerequisites | ReleaseWorkflow Compromise                                                                           |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                            |
| Remediation Effort         | Low                                                                                                  |
| Mitigation Type            | Standard Mitigation                                                                                  |
| Component                  | ReleaseWorkflow                                                                                      |
| Related Threats            | [T07.T](2-stride-analysis.md#releaseworkflow)                                                        |

#### Description

The release job uploads only the `tar.gz` and `zip` archives. It publishes no
checksum file, no signature and no build provenance attestation. A user who
downloads a binary cannot check that it is the one the workflow built, and a
replaced release asset cannot be detected.

#### Evidence

**Prerequisite basis:** an attacker must be able to replace or alter a published
asset, which needs control of the release or the workflow
(`.github/workflows/release.yml`).

`.github/workflows/release.yml`: the `release` job runs
`softprops/action-gh-release@v2` with `files: artifacts/*`; no step creates
`SHA256SUMS`, a signature or an attestation.

#### Remediation

Generate a checksum file for all archives, sign it (for example with Sigstore
keyless signing), and add a build provenance attestation
(`actions/attest-build-provenance`). Document the verification command in the
README.

#### Verification

Download a release and verify the archive against the published checksum and
signature or attestation.

### FIND-14: Server database file holds plaintext data with default file permissions

| Attribute                  | Value                                                                                                             |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Moderate                                                                                                          |
| CVSS 4.0                   | 8.4 (CVSS:4.0/AV:L/AC:L/AT:N/PR:L/UI:N/VC:H/VI:H/VA:N/SC:N/SI:N/SA:N)                                             |
| CWE                        | [CWE-732](https://cwe.mitre.org/data/definitions/732.html): Incorrect Permission Assignment for Critical Resource |
| OWASP                      | A02:2025 – Security Misconfiguration                                                                              |
| Exploitation Prerequisites | Host/OS Access                                                                                                    |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                                         |
| Remediation Effort         | Low                                                                                                               |
| Mitigation Type            | Standard Mitigation                                                                                               |
| Component                  | BomscanServerDB                                                                                                   |
| Related Threats            | [T06.T](2-stride-analysis.md#bomscanserverdb), [T06.I](2-stride-analysis.md#bomscanserverdb)                      |

#### Description

The server opens `bomscan-server.db` in its current working directory and does
not set file permissions, so the mode depends on SQLite's default and the
process umask. The file holds all email addresses and full reports in plaintext.
A local user who can read it learns every customer's component inventory; a user
who can write it can insert an `api_keys` row with a known hash and so create a
working key for any account.

#### Evidence

**Prerequisite basis:** the attacker needs local access to the server host
(`crates/bomscan-server/src/main.rs`, `Connection::open("bomscan-server.db")`).

`crates/bomscan-server/src/db.rs`, `init`: `accounts.email` and
`scans.report_json` are `TEXT` columns with no encryption.

#### Remediation

Run the server as a dedicated user with a private working directory (mode 0700),
set a restrictive umask before opening the database, and make the database path
configurable so it can live on an encrypted volume.

#### Verification

Start the server and confirm with `ls -l` that the database file is readable and
writable only by the service user.

### FIND-15: Scan upload trusts any configured server URL

| Attribute                  | Value                                                                                                                          |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| SDL Bugbar Severity        | Moderate                                                                                                                       |
| CVSS 4.0                   | 6.9 (CVSS:4.0/AV:L/AC:L/AT:N/PR:L/UI:N/VC:H/VI:N/VA:L/SC:N/SI:N/SA:N)                                                          |
| CWE                        | [CWE-200](https://cwe.mitre.org/data/definitions/200.html): Exposure of Sensitive Information to an Unauthorized Actor         |
| OWASP                      | A06:2025 – Insecure Design                                                                                                     |
| Exploitation Prerequisites | Host/OS Access                                                                                                                 |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                                                      |
| Remediation Effort         | Low                                                                                                                            |
| Mitigation Type            | Custom Mitigation                                                                                                              |
| Component                  | BomscanCLI                                                                                                                     |
| Related Threats            | [T01.S](2-stride-analysis.md#bomscancli), [T01.I2](2-stride-analysis.md#bomscancli), [T01.D2](2-stride-analysis.md#bomscancli) |

#### Description

With `--sync`, the CLI posts the full `AnalysisReport` and the Bearer key to
`--server` or `BOMSCAN_SERVER_URL`. Any URL is accepted, including `http://`,
and the default is `https://api.shieldbom.com`, a host that an organization
running its own server may not control. Whoever can change the environment of a
CI job can redirect the key and report. The upload client also has no request
timeout, so a stalled server blocks the job.

#### Evidence

**Prerequisite basis:** the URL comes from the command line or the environment
of the host that runs the CLI (`crates/bomscan-cli/src/cli.rs`,
`env = "BOMSCAN_SERVER_URL"`, `default_value = "https://api.shieldbom.com"`).

`crates/bomscan-cli/src/main.rs`, `sync_to_server`: `client_builder()?.build()?`
without `.timeout(...)`, then
`.post(&url).header("Authorization", format!("Bearer {}", api_key))`.

#### Remediation

Require an explicit `--server` when `--sync` is used, refuse `http://` except
for loopback addresses, print the target host before upload, and set connect and
request timeouts on the upload client.

#### Verification

Run `bomscan scan FILE --sync` without `--server` and confirm an error; run it
against a server that never answers and confirm that it fails after the timeout.

### FIND-16: API key accepted as a command-line argument

| Attribute                  | Value                                                                                                                 |
| -------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Moderate                                                                                                              |
| CVSS 4.0                   | 6.8 (CVSS:4.0/AV:L/AC:L/AT:N/PR:L/UI:N/VC:H/VI:N/VA:N/SC:N/SI:N/SA:N)                                                 |
| CWE                        | [CWE-214](https://cwe.mitre.org/data/definitions/214.html): Invocation of Process Using Visible Sensitive Information |
| OWASP                      | A04:2025 – Cryptographic Failures                                                                                     |
| Exploitation Prerequisites | Host/OS Access                                                                                                        |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                                             |
| Remediation Effort         | Low                                                                                                                   |
| Mitigation Type            | Custom Mitigation                                                                                                     |
| Component                  | BomscanCLI                                                                                                            |
| Related Threats            | [T01.I](2-stride-analysis.md#bomscancli)                                                                              |

#### Description

The CLI accepts the server API key as `--api-key VALUE`. Command-line arguments
are visible to other users of the host in process listings and often appear in
CI logs and shell history. Because keys cannot be revoked (FIND-09), a key seen
there stays usable.

#### Evidence

**Prerequisite basis:** reading another process's arguments needs local access
to the host that runs the CLI.

`crates/bomscan-cli/src/cli.rs`:
`#[arg(long, env = "BOMSCAN_API_KEY")] pub api_key: Option<String>`.

#### Remediation

Document `BOMSCAN_API_KEY` as the only supported way to pass the key, and
deprecate or remove the `--api-key` flag, or accept a key file path instead.

#### Verification

Confirm that `bomscan scan --help` no longer offers `--api-key VALUE` and that
`--sync` works with the environment variable alone.

### FIND-17: db import installs unauthenticated database files

| Attribute                  | Value                                                                                                      |
| -------------------------- | ---------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Moderate                                                                                                   |
| CVSS 4.0                   | 6.7 (CVSS:4.0/AV:L/AC:L/AT:N/PR:N/UI:A/VC:N/VI:H/VA:N/SC:N/SI:N/SA:N)                                      |
| CWE                        | [CWE-345](https://cwe.mitre.org/data/definitions/345.html): Insufficient Verification of Data Authenticity |
| OWASP                      | A08:2025 – Software or Data Integrity Failures                                                             |
| Exploitation Prerequisites | Host/OS Access                                                                                             |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                                  |
| Remediation Effort         | Medium                                                                                                     |
| Mitigation Type            | Custom Mitigation                                                                                          |
| Component                  | VulnDB                                                                                                     |
| Related Threats            | [T03.T](2-stride-analysis.md#vulndb)                                                                       |

#### Description

`bomscan db import FILE` checks only that the file opens as SQLite and has
`vulnerabilities` and `metadata` tables, then copies it over
`$HOME/.bomscan/vuln.db`. The air-gapped transfer this command exists for has no
checksum or signature step. A file altered on the way, or supplied by an
attacker, can remove advisories so that `scan --offline` reports a clean result.

#### Evidence

**Prerequisite basis:** the attacker must supply or modify the file that the
operator imports on the offline host.

`crates/bomscan-core/src/db/mod.rs`: `import` calls `validate_bomscan_db` (table
checks in `sqlite_master`) and `fs::copy`; `export` is a plain `fs::copy` with
no checksum output.

#### Remediation

Write a SHA-256 checksum (and optionally a signature) next to the export, and
make `import` verify it before copying. Show the database's `last_updated` and
record count before replacing the existing file.

#### Verification

Modify one row of an exported database and confirm that `db import` rejects it.

### FIND-18: SBOM content is not authenticated

| Attribute                  | Value                                                                                                      |
| -------------------------- | ---------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Moderate                                                                                                   |
| CVSS 4.0                   | 6.7 (CVSS:4.0/AV:L/AC:L/AT:N/PR:N/UI:A/VC:N/VI:H/VA:N/SC:N/SI:N/SA:N)                                      |
| CWE                        | [CWE-345](https://cwe.mitre.org/data/definitions/345.html): Insufficient Verification of Data Authenticity |
| OWASP                      | A08:2025 – Software or Data Integrity Failures                                                             |
| Exploitation Prerequisites | SbomFile Compromise                                                                                        |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                                  |
| Remediation Effort         | High                                                                                                       |
| Mitigation Type            | Transfer Risk                                                                                              |
| Component                  | SbomFile                                                                                                   |
| Related Threats            | [T02.T2](2-stride-analysis.md#sbomfile)                                                                    |

#### Description

bomscan evaluates the components that the SBOM lists and nothing else. It does
not check a signature or attestation on the SBOM and cannot detect components
that the author left out or renamed. A supplier or attacker who controls the
SBOM controls which vulnerabilities the report can show.

#### Evidence

**Prerequisite basis:** the attacker must author or modify the SBOM file before
the operator scans it.

`crates/bomscan-core/src/parser/mod.rs`, `parse_sbom`: reads and parses the file
with no authenticity check; SBOM `checksums` and `hashes` are parsed as data
(`crates/bomscan-core/src/parser/spdx.rs`) but not verified.

#### Remediation

Document that scan results are only as trustworthy as the SBOM. Verify SBOM
signatures or attestations in the pipeline before the scan, or generate the SBOM
in the same trusted pipeline.

#### Verification

Confirm that the pipeline documentation and configuration verify the SBOM
signature before `bomscan scan` runs.

### FIND-19: db update records freshness after failed fetches

| Attribute                  | Value                                                                                         |
| -------------------------- | --------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Moderate                                                                                      |
| CVSS 4.0                   | 6.3 (CVSS:4.0/AV:N/AC:H/AT:P/PR:N/UI:N/VC:N/VI:L/VA:N/SC:N/SI:N/SA:N)                         |
| CWE                        | [CWE-392](https://cwe.mitre.org/data/definitions/392.html): Missing Report of Error Condition |
| OWASP                      | A10:2025 – Mishandling of Exceptional Conditions                                              |
| Exploitation Prerequisites | OSVAPI Compromise                                                                             |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                     |
| Remediation Effort         | Low                                                                                           |
| Mitigation Type            | Custom Mitigation                                                                             |
| Component                  | VulnDB                                                                                        |
| Related Threats            | [T03.T2](2-stride-analysis.md#vulndb)                                                         |

#### Description

`db update` queries OSV for each seed package and only prints a message to
stderr when a request fails, the status is not a success or the body cannot be
parsed. After the loop it always writes the current time as `last_updated`. If
OSV is unreachable or blocked, the database keeps its old content but the
staleness check treats it as current.

#### Evidence

**Prerequisite basis:** OSV must fail or be blocked for the update run.

`crates/bomscan-core/src/db/mod.rs`, `update`: the `Err(_)`, non-success and
network-error arms only call `eprintln!`; then
`INSERT OR REPLACE INTO metadata (key, value) VALUES ('last_updated', ?1)` runs
unconditionally.

#### Remediation

Write `last_updated` only if all (or a defined share of) fetches succeeded, and
return a non-zero exit code otherwise.

#### Verification

Run `bomscan db update` with the network disabled and confirm that `db info`
still shows the previous `last_updated` and that the command exits non-zero.

### FIND-20: Vulnerability data from third parties is trusted without cross-check

| Attribute                  | Value                                                                                                             |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Low                                                                                                               |
| CVSS 4.0                   | 6.3 (CVSS:4.0/AV:N/AC:H/AT:P/PR:N/UI:N/VC:N/VI:L/VA:N/SC:N/SI:N/SA:N)                                             |
| CWE                        | [CWE-345](https://cwe.mitre.org/data/definitions/345.html): Insufficient Verification of Data Authenticity        |
| OWASP                      | A08:2025 – Software or Data Integrity Failures                                                                    |
| Exploitation Prerequisites | OSVAPI Compromise                                                                                                 |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                                         |
| Remediation Effort         | High                                                                                                              |
| Mitigation Type            | Transfer Risk                                                                                                     |
| Component                  | OSVAPI                                                                                                            |
| Related Threats            | [T08.T](2-stride-analysis.md#osvapi), [T09.T](2-stride-analysis.md#nvdapi), [T10.T](2-stride-analysis.md#cisakev) |

#### Description

Scan results depend entirely on the answers of OSV.dev, NVD and the CISA KEV
feed. TLS protects the transport (FIND-22), but a compromised or faulty service
can omit advisories, change severities or KEV flags, and bomscan has no second
source to detect it. This is inherent to the design and is documented here so
that the risk is transferred knowingly.

#### Evidence

**Prerequisite basis:** the upstream service itself must return wrong data.

`crates/bomscan-core/src/vuln/osv.rs`, `nvd.rs` and `kev.rs` deserialize the
answers and use them directly; no signature or consistency check exists.

#### Remediation

Document the dependency in the user documentation. Where assurance matters,
compare results from two sources (for example OSV and NVD with `--nvd`) and
review unexpected drops in findings.

#### Verification

Confirm that the user documentation names the data sources and their trust
assumption.

### FIND-21: Component inventory is sent to OSV.dev and NVD

| Attribute                  | Value                                                                                                         |
| -------------------------- | ------------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Low                                                                                                           |
| CVSS 4.0                   | 6.3 (CVSS:4.0/AV:N/AC:H/AT:P/PR:N/UI:N/VC:L/VI:N/VA:N/SC:N/SI:N/SA:N)                                         |
| CWE                        | [CWE-201](https://cwe.mitre.org/data/definitions/201.html): Insertion of Sensitive Information Into Sent Data |
| OWASP                      | A06:2025 – Insecure Design                                                                                    |
| Exploitation Prerequisites | OSVAPI Compromise                                                                                             |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                                     |
| Remediation Effort         | Low                                                                                                           |
| Mitigation Type            | Transfer Risk                                                                                                 |
| Component                  | OSVAPI                                                                                                        |
| Related Threats            | [T08.I](2-stride-analysis.md#osvapi), [T09.I](2-stride-analysis.md#nvdapi)                                    |

#### Description

An online scan sends each component's PURL and version to OSV.dev and CPE or
keyword queries to NVD. Together these requests reveal the product's component
inventory, and with it the likely open vulnerabilities, to the service operators
and to anyone who obtains their request logs. `scan --offline` avoids this.

#### Evidence

**Prerequisite basis:** the information reaches only the operator of the
external service or someone who compromises it.

`crates/bomscan-core/src/vuln/osv.rs` (`POST` to the OSV query URL with the
PURL) and `crates/bomscan-core/src/vuln/nvd.rs` (`GET` with CPE or keyword
parameters).

#### Remediation

State in the user documentation which data leaves the host in online mode and
recommend `db update` plus `scan --offline` for confidential products.

#### Verification

Confirm that the documentation lists the transmitted fields and the offline
alternative.

### FIND-22: Existing control: outbound TLS policy and scan-gap handling

| Attribute                  | Value                                                                                                                                                                                                                                |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| SDL Bugbar Severity        | Low                                                                                                                                                                                                                                  |
| CVSS 4.0                   | 6.3 (CVSS:4.0/AV:N/AC:H/AT:P/PR:N/UI:N/VC:N/VI:L/VA:L/SC:N/SI:N/SA:N)                                                                                                                                                                |
| CWE                        | [CWE-295](https://cwe.mitre.org/data/definitions/295.html): Improper Certificate Validation                                                                                                                                          |
| OWASP                      | A04:2025 – Cryptographic Failures                                                                                                                                                                                                    |
| Exploitation Prerequisites | OSVAPI Compromise                                                                                                                                                                                                                    |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                                                                                                                                                            |
| Remediation Effort         | Low                                                                                                                                                                                                                                  |
| Mitigation Type            | Existing Control                                                                                                                                                                                                                     |
| Component                  | OSVAPI                                                                                                                                                                                                                               |
| Related Threats            | [T08.S](2-stride-analysis.md#osvapi), [T09.S](2-stride-analysis.md#nvdapi), [T10.S](2-stride-analysis.md#cisakev), [T08.D](2-stride-analysis.md#osvapi), [T09.D](2-stride-analysis.md#nvdapi), [T10.D](2-stride-analysis.md#cisakev) |

#### Description

This finding documents controls that are in place. All outbound clients come
from `http::client_builder`, which uses rustls with the *ring* provider and
trusts only the Mozilla roots bundled through `webpki-root-certs`; the operating
system store is not used. Each client sets connect and request timeouts, paging
is capped (OSV 10 pages, NVD 5 pages), NVD retries retryable errors up to 3
times, and failed lookups become scan gaps that force exit code 2 instead of a
silent clean result. The residual score reflects that a trusted CA could still
misissue a certificate and that response bodies have no size limit other than
the timeout.

#### Evidence

**Prerequisite basis:** defeating these controls needs a compromised upstream
service or certificate authority.

- `crates/bomscan-core/src/http.rs`: `install_ring_provider`, `bundled_roots`,
  `tls_certs_only`, with tests `every_bundled_root_is_used` and
  `ring_is_the_process_crypto_provider`.
- `crates/bomscan-core/src/vuln/osv.rs` (`MAX_PAGES = 10`, 10 s and 30 s
  timeouts), `nvd.rs` (`MAX_PAGES = 5`, `MAX_ATTEMPTS = 3`, 10 s and 60 s),
  `kev.rs` (10 s and 30 s), `vuln/mod.rs` (`kev_gap`).

#### Remediation

Keep the policy. Add a maximum response size for the OSV, NVD and KEV clients,
and plan the move to a provider with post-quantum key exchange (see the
cryptographic inventory).

#### Verification

Run the `http.rs` unit tests and a scan with the network disabled; confirm exit
code 2 and listed scan gaps.

### FIND-23: Reports contain the full component inventory

| Attribute                  | Value                                                                                                                                       |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Low                                                                                                                                         |
| CVSS 4.0                   | 4.8 (CVSS:4.0/AV:L/AC:L/AT:N/PR:L/UI:N/VC:L/VI:N/VA:N/SC:N/SI:N/SA:N)                                                                       |
| CWE                        | [CWE-538](https://cwe.mitre.org/data/definitions/538.html): Insertion of Sensitive Information into Externally-Accessible File or Directory |
| OWASP                      | A06:2025 – Insecure Design                                                                                                                  |
| Exploitation Prerequisites | Host/OS Access                                                                                                                              |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                                                                   |
| Remediation Effort         | Low                                                                                                                                         |
| Mitigation Type            | Transfer Risk                                                                                                                               |
| Component                  | ReportFiles                                                                                                                                 |
| Related Threats            | [T04.I](2-stride-analysis.md#reportfiles)                                                                                                   |

#### Description

JSON, SARIF, HTML and CRA reports list every component and every open
vulnerability. In CI they are often kept as build artifacts or uploaded to code
scanning, where everyone with repository read access can see them. The CLI
cannot control where the operator stores them.

#### Evidence

**Prerequisite basis:** reading the reports needs access to the host or to the
artifact store where they are kept.

`crates/bomscan-core/src/report/` renders the full `AnalysisReport`; the `init`
templates in `crates/bomscan-cli/src/init.rs` write CI workflows that run the
scan.

#### Remediation

Document in the user guide that reports are sensitive and recommend short
artifact retention and restricted access.

#### Verification

Confirm that the generated CI templates and the user guide state the sensitivity
and the retention setting.

### FIND-24: Offline PURL match treats LIKE wildcards and name prefixes as matches

| Attribute                  | Value                                                                                                                |
| -------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Low                                                                                                                  |
| CVSS 4.0                   | 4.6 (CVSS:4.0/AV:L/AC:L/AT:N/PR:N/UI:A/VC:N/VI:L/VA:N/SC:N/SI:N/SA:N)                                                |
| CWE                        | [CWE-155](https://cwe.mitre.org/data/definitions/155.html): Improper Neutralization of Wildcards or Matching Symbols |
| OWASP                      | A05:2025 – Injection                                                                                                 |
| Exploitation Prerequisites | SbomFile Compromise                                                                                                  |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                                            |
| Remediation Effort         | Low                                                                                                                  |
| Mitigation Type            | Custom Mitigation                                                                                                    |
| Component                  | VulnDB                                                                                                               |
| Related Threats            | [T03.A](2-stride-analysis.md#vulndb)                                                                                 |

#### Description

In offline mode the PURL lookup strips the version and runs `WHERE purl LIKE ?1`
with the pattern `prefix%`. There is no boundary after the package name, so
`pkg:npm/lodash` also matches `pkg:npm/lodash.merge` and `pkg:npm/lodash-es`.
The `%` and `_` characters inside the PURL are not escaped, so a crafted PURL
can match many unrelated records. The name fallback uses `%/name` with the same
issue. The version filter removes some, but not all, false matches. The query
stays parameterized, so this is not SQL injection.

#### Evidence

**Prerequisite basis:** the PURL comes from the SBOM that the operator scans.

`crates/bomscan-core/src/db/mod.rs`: `WHERE purl LIKE ?1` with
`format!("{}%", purl_prefix)`, and
`WHERE affected_package = ?1 OR affected_package LIKE ?2` with
`format!("%/{}", component.name)`.

#### Remediation

Match the exact PURL without version (`purl = ?1` on a normalized column, or
`LIKE ?1 ESCAPE '\'` with escaped wildcards and an explicit `@` boundary).

#### Verification

Add a unit test with records for `pkg:npm/lodash` and `pkg:npm/lodash.merge` and
confirm that a `pkg:npm/lodash` component matches only the first.

### FIND-25: Existing control: SBOM input limits and output encoding

| Attribute                  | Value                                                                                                                                                                                                                                                     |
| -------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Low                                                                                                                                                                                                                                                       |
| CVSS 4.0                   | 4.6 (CVSS:4.0/AV:L/AC:L/AT:N/PR:N/UI:A/VC:N/VI:N/VA:L/SC:N/SI:N/SA:N)                                                                                                                                                                                     |
| CWE                        | [CWE-611](https://cwe.mitre.org/data/definitions/611.html): Improper Restriction of XML External Entity Reference                                                                                                                                         |
| OWASP                      | A05:2025 – Injection                                                                                                                                                                                                                                      |
| Exploitation Prerequisites | SbomFile Compromise                                                                                                                                                                                                                                       |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                                                                                                                                                                                 |
| Remediation Effort         | Low                                                                                                                                                                                                                                                       |
| Mitigation Type            | Existing Control                                                                                                                                                                                                                                          |
| Component                  | BomscanCLI                                                                                                                                                                                                                                                |
| Related Threats            | [T01.T](2-stride-analysis.md#bomscancli), [T01.D](2-stride-analysis.md#bomscancli), [T02.T](2-stride-analysis.md#sbomfile), [T02.D](2-stride-analysis.md#sbomfile), [T04.T](2-stride-analysis.md#reportfiles), [T04.T2](2-stride-analysis.md#reportfiles) |

#### Description

This finding documents controls that are in place. `parse_sbom` checks the file
size before reading it (50 MiB) and rejects more than 100,000 components. The
CycloneDX XML parser rejects any `<!DOCTYPE` or `<!ENTITY` declaration. Strings
from the SBOM are cleaned of ANSI escape sequences and control characters for
terminal output, and the HTML and CRA reports are rendered with Tera
autoescaping. `bomscan init` does not overwrite existing files without
`--force`. The parsers are covered by property tests and by cargo-fuzz,
honggfuzz and AFL++ targets. The residual score covers the work that a file
within the limits can still cause.

#### Evidence

**Prerequisite basis:** the SBOM must be crafted by its author or an attacker
before the operator scans it.

- `crates/bomscan-core/src/parser/mod.rs`: `MAX_FILE_SIZE`,
  `MAX_COMPONENT_COUNT`, `sanitize_component_name`.
- `crates/bomscan-core/src/parser/cyclonedx.rs`: DOCTYPE and ENTITY check with
  tests.
- `crates/bomscan-core/src/report/mod.rs`: `strip_ansi`.
- `crates/bomscan-core/src/report/html.rs` and `cra.rs`: Tera templates named
  `.html`.
- `crates/bomscan-cli/src/init.rs`, `write_file`: `--force` check.

#### Remediation

Keep the controls and their tests. Keep the fuzz targets in the scheduled deep
testing workflow.

#### Verification

Run `cargo test -p bomscan-core` and confirm the limit, DOCTYPE and escaping
tests pass.

### FIND-26: Existing control: API keys stored as SHA-256 hashes

| Attribute                  | Value                                                                                       |
| -------------------------- | ------------------------------------------------------------------------------------------- |
| SDL Bugbar Severity        | Low                                                                                         |
| CVSS 4.0                   | 4.6 (CVSS:4.0/AV:L/AC:L/AT:N/PR:H/UI:N/VC:L/VI:N/VA:N/SC:N/SI:N/SA:N)                       |
| CWE                        | [CWE-256](https://cwe.mitre.org/data/definitions/256.html): Plaintext Storage of a Password |
| OWASP                      | A04:2025 – Cryptographic Failures                                                           |
| Exploitation Prerequisites | Host/OS Access                                                                              |
| Exploitability Tier        | Tier 3 — Defense-in-Depth                                                                   |
| Remediation Effort         | Low                                                                                         |
| Mitigation Type            | Existing Control                                                                            |
| Component                  | BomscanServerDB                                                                             |
| Related Threats            | [T06.I2](2-stride-analysis.md#bomscanserverdb)                                              |

#### Description

This finding documents a control that is in place. A key is `sk_live_` followed
by 40 hex characters from 20 bytes of `rand::fill` (160 bits). Only the SHA-256
hex digest and a 15-character prefix (`sk_live_` plus 7 hex characters, 28 bits)
are stored. With 132 unknown bits, a stolen hash cannot be reversed by brute
force, so an unsalted fast hash is adequate here. The residual score reflects
that the prefix is stored in clear.

#### Evidence

**Prerequisite basis:** reading the hashes requires access to the database file
on the server host.

`crates/bomscan-server/src/db.rs`: `generate_api_key`, `hash_key`, and the tests
`hash_key_matches_sha256_known_answers` and
`generated_api_keys_have_the_documented_shape`.

#### Remediation

Keep the scheme. If shorter or user-chosen secrets are ever added, switch to a
keyed hash (HMAC with a server secret) or a password hash.

#### Verification

Run `cargo test -p bomscan-server` and confirm that the known-answer and
key-shape tests pass.

## Threat Coverage Verification

| Threat ID | Finding ID | Status                   |
| --------- | ---------- | ------------------------ |
| T01.S     | FIND-15    | ✅ Covered (FIND-15)     |
| T01.T     | FIND-25    | ✅ Mitigated (FIND-25)   |
| T01.I     | FIND-16    | ✅ Covered (FIND-16)     |
| T01.I2    | FIND-15    | ✅ Covered (FIND-15)     |
| T01.D     | FIND-25    | ✅ Mitigated (FIND-25)   |
| T01.D2    | FIND-15    | ✅ Covered (FIND-15)     |
| T02.T     | FIND-25    | ✅ Mitigated (FIND-25)   |
| T02.T2    | FIND-18    | ✅ Covered (FIND-18)     |
| T02.D     | FIND-25    | ✅ Mitigated (FIND-25)   |
| T03.T     | FIND-17    | ✅ Covered (FIND-17)     |
| T03.T2    | FIND-19    | ✅ Covered (FIND-19)     |
| T03.A     | FIND-24    | ✅ Covered (FIND-24)     |
| T04.T     | FIND-25    | ✅ Mitigated (FIND-25)   |
| T04.T2    | FIND-25    | ✅ Mitigated (FIND-25)   |
| T04.I     | FIND-23    | ✅ Covered (FIND-23)     |
| T05.S     | FIND-01    | ✅ Covered (FIND-01)     |
| T05.T     | FIND-06    | ✅ Mitigated (FIND-06)   |
| T05.R     | FIND-03    | ✅ Covered (FIND-03)     |
| T05.I     | FIND-04    | ✅ Covered (FIND-04)     |
| T05.I2    | FIND-05    | ✅ Covered (FIND-05)     |
| T05.D     | FIND-02    | ✅ Covered (FIND-02)     |
| T05.D2    | FIND-06    | ✅ Mitigated (FIND-06)   |
| T05.S2    | FIND-07    | ✅ Covered (FIND-07)     |
| T05.S3    | FIND-09    | ✅ Covered (FIND-09)     |
| T05.I3    | FIND-07    | ✅ Covered (FIND-07)     |
| T05.D3    | FIND-08    | ✅ Covered (FIND-08)     |
| T05.E     | FIND-11    | ✅ Mitigated (FIND-11)   |
| T05.A     | FIND-10    | ✅ Covered (FIND-10)     |
| T06.T     | FIND-14    | ✅ Covered (FIND-14)     |
| T06.I     | FIND-14    | ✅ Covered (FIND-14)     |
| T06.I2    | FIND-26    | ✅ Mitigated (FIND-26)   |
| T07.S     | —          | 🔄 Mitigated by Platform |
| T07.T     | FIND-13    | ✅ Covered (FIND-13)     |
| T07.T2    | FIND-12    | ✅ Covered (FIND-12)     |
| T07.E     | FIND-12    | ✅ Covered (FIND-12)     |
| T08.S     | FIND-22    | ✅ Mitigated (FIND-22)   |
| T08.T     | FIND-20    | ✅ Covered (FIND-20)     |
| T08.I     | FIND-21    | ✅ Covered (FIND-21)     |
| T08.D     | FIND-22    | ✅ Mitigated (FIND-22)   |
| T09.S     | FIND-22    | ✅ Mitigated (FIND-22)   |
| T09.T     | FIND-20    | ✅ Covered (FIND-20)     |
| T09.I     | FIND-21    | ✅ Covered (FIND-21)     |
| T09.D     | FIND-22    | ✅ Mitigated (FIND-22)   |
| T10.S     | FIND-22    | ✅ Mitigated (FIND-22)   |
| T10.T     | FIND-20    | ✅ Covered (FIND-20)     |
| T10.D     | FIND-22    | ✅ Mitigated (FIND-22)   |

## References

### Methodology, Scoring and Taxonomy

- [STRIDE threat categories](https://learn.microsoft.com/en-us/azure/security/develop/threat-modeling-tool-threats)
- [Microsoft SDL Bug Bar](https://www.microsoft.com/en-us/msrc/sdlbugbar)
- [CVSS v4.0 specification (FIRST)](https://www.first.org/cvss/v4.0/specification-document)
- [Common Weakness Enumeration (MITRE)](https://cwe.mitre.org/)
- [OWASP Top 10:2025](https://owasp.org/Top10/2025/)
- [Traffic Light Protocol 2.0 (FIRST)](https://www.first.org/tlp/)

### Specifications and External Services

- [SPDX 2.3 specification](https://spdx.github.io/spdx-spec/v2.3/)
- [CycloneDX specification overview](https://cyclonedx.org/specification/overview/)
- [Package URL (PURL) specification](https://github.com/package-url/purl-spec)
- [OSV API](https://google.github.io/osv.dev/api/)
- [NVD CVE API 2.0](https://nvd.nist.gov/developers/vulnerabilities)
- [CISA Known Exploited Vulnerabilities catalog](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)

### Supply Chain

- [GitHub Actions security hardening](https://docs.github.com/en/actions/security-guides/security-hardening-for-github-actions)
- [Sigstore documentation](https://docs.sigstore.dev/)
- [attest-build-provenance action](https://github.com/actions/attest-build-provenance)

### Libraries and Tools

- [axum 0.8 default body limit](https://docs.rs/axum/0.8/axum/extract/struct.DefaultBodyLimit.html)
- [tower-http](https://docs.rs/tower-http/)
- [tower_governor](https://docs.rs/tower_governor/)
- [tokio](https://docs.rs/tokio/)
- [serde_json](https://docs.rs/serde_json/)
- [Tera template engine](https://keats.github.io/tera/)
- [rusqlite](https://docs.rs/rusqlite/)
- [SQLite documentation](https://www.sqlite.org/docs.html)
- [rustls](https://docs.rs/rustls/)
- [ring](https://docs.rs/ring/)
- [webpki-root-certs](https://docs.rs/webpki-root-certs/)
- [rand](https://docs.rs/rand/)
- [uuid](https://docs.rs/uuid/)
- [cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html)
- [cargo-fuzz](https://rust-fuzz.github.io/book/cargo-fuzz.html)

### Internal Documents

- [Assessment summary](0-assessment.md)
- [Architecture overview](0.1-architecture.md)
- [Threat model](1-threatmodel.md)
- [STRIDE and abuse case analysis](2-stride-analysis.md)
- [Threat inventory](threat-inventory.json)
- [STRIDE overview of bomscan](../stride.md)
- [Microsoft Threat Modeling Tool model](../bomscan.tm7)

### Source Files

- [CLI arguments](../../../crates/bomscan-cli/src/cli.rs)
- [CLI init templates](../../../crates/bomscan-cli/src/init.rs)
- [CLI entry point](../../../crates/bomscan-cli/src/main.rs)
- [Local vulnerability database](../../../crates/bomscan-core/src/db/mod.rs)
- [Outbound HTTP client](../../../crates/bomscan-core/src/http.rs)
- [Parser entry point](../../../crates/bomscan-core/src/parser/mod.rs)
- [CycloneDX parser](../../../crates/bomscan-core/src/parser/cyclonedx.rs)
- [SPDX parser](../../../crates/bomscan-core/src/parser/spdx.rs)
- [Report generators](../../../crates/bomscan-core/src/report/mod.rs)
- [HTML report](../../../crates/bomscan-core/src/report/html.rs)
- [NVD client](../../../crates/bomscan-core/src/vuln/nvd.rs)
- [OSV client](../../../crates/bomscan-core/src/vuln/osv.rs)
- [Server manifest](../../../crates/bomscan-server/Cargo.toml)
- [Server entry point](../../../crates/bomscan-server/src/main.rs)
- [Server database and API keys](../../../crates/bomscan-server/src/db.rs)
- [Server error mapping](../../../crates/bomscan-server/src/errors.rs)
- [Route table and authentication middleware](../../../crates/bomscan-server/src/routes/mod.rs)
- [Registration route](../../../crates/bomscan-server/src/routes/auth.rs)
- [Scan routes](../../../crates/bomscan-server/src/routes/scans.rs)
- [Release workflow](../../../.github/workflows/release.yml)

**TLP:AMBER**: share with need-to-know members of the recipient's organization
and its clients only.
