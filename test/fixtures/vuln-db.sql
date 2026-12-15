-- SPDX-License-Identifier: Apache-2.0
-- SPDX-FileCopyrightText: 2026 ndaal Gesellschaft für Sicherheit in der Informationstechnik mbH & Co KG, Cologne
-- SPDX-FileCopyrightText: Author: Pierre Gronau <Pierre.Gronau@ndaal.eu>
--
-- Fixture vulnerability database for the Playwright and Bruno suites.
-- Build:  sqlite3 vuln.db < test/fixtures/vuln-db.sql
-- Then:   HOME=<tmp> shieldbom db import vuln.db
--         HOME=<tmp> shieldbom scan <sbom> --offline --allow-stale ...
-- Same schema as init_schema in crates/shieldbom-core/src/db/mod.rs. The
-- data is fixed so the rendered reports are deterministic; the IDs are
-- fixture IDs, not real advisories.

CREATE TABLE vulnerabilities (
    id           TEXT NOT NULL,
    aliases      TEXT NOT NULL DEFAULT '',
    summary      TEXT NOT NULL DEFAULT '',
    details      TEXT NOT NULL DEFAULT '',
    severity     TEXT NOT NULL DEFAULT 'UNKNOWN',
    score        REAL,
    published    TEXT,
    modified     TEXT,
    affected_package  TEXT NOT NULL DEFAULT '',
    affected_versions TEXT NOT NULL DEFAULT '',
    purl         TEXT NOT NULL DEFAULT '',
    source       TEXT NOT NULL DEFAULT 'OSV',
    UNIQUE(id, purl)
);
CREATE INDEX idx_vuln_purl ON vulnerabilities(purl);
CREATE INDEX idx_vuln_package ON vulnerabilities(affected_package);
CREATE INDEX idx_vuln_id ON vulnerabilities(id);

CREATE TABLE metadata (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

INSERT INTO vulnerabilities (id, summary, severity, score, affected_package, affected_versions, purl) VALUES
  ('FIXTURE-0001', 'Fixture: critical heap overflow in zlib', 'CRITICAL', 9.8, 'zlib', '1.2.13', 'pkg:generic/zlib@1.2.13'),
  ('FIXTURE-0002', 'Fixture: high-severity flaw in OpenSSL', 'HIGH', 7.5, 'openssl', '3.0.8', 'pkg:generic/openssl@3.0.8'),
  ('FIXTURE-XSS', '<script>window.__shieldbomXss = 1</script><img src=x onerror="window.__shieldbomXss = 2">', 'MEDIUM', 5.0, 'xss-probe', '1.0.0', 'pkg:generic/xss-probe@1.0.0');

INSERT INTO metadata (key, value) VALUES
  ('last_updated', '2026-01-01T00:00:00Z'),
  ('record_count', '3'),
  ('source', 'shieldbom test fixture');
