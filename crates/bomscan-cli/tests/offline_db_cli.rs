//! End-to-end tests for the local vulnerability database: the schema version
//! check, reading a database written by bomscan 0.3.8 or older, and the
//! offline PURL match. Each test runs the real binary with a private `$HOME`.

use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::prelude::*;

struct Env {
    tmp: tempfile::TempDir,
}

impl Env {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("home/.bomscan")).unwrap();
        Self { tmp }
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.tmp.path().join(rel)
    }

    fn db(&self) -> PathBuf {
        self.path("home/.bomscan/vuln.db")
    }

    fn bomscan(&self) -> Command {
        let mut cmd = Command::cargo_bin("bomscan").unwrap();
        cmd.env("HOME", self.path("home"))
            .env_remove("BOMSCAN_NVD_API_KEY")
            .current_dir(self.tmp.path());
        cmd
    }
}

/// The layout bomscan 0.3.8 and older wrote: no schema version, no `ranges`
/// column, no `coverage` table.
fn legacy_db(path: &Path) {
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.execute_batch(
        "CREATE TABLE vulnerabilities (
            id TEXT NOT NULL, aliases TEXT NOT NULL DEFAULT '',
            summary TEXT NOT NULL DEFAULT '', details TEXT NOT NULL DEFAULT '',
            severity TEXT NOT NULL DEFAULT 'UNKNOWN', score REAL,
            published TEXT, modified TEXT,
            affected_package TEXT NOT NULL DEFAULT '',
            affected_versions TEXT NOT NULL DEFAULT '',
            purl TEXT NOT NULL DEFAULT '', source TEXT NOT NULL DEFAULT 'OSV',
            UNIQUE(id, purl));
         CREATE TABLE metadata (key TEXT PRIMARY KEY, value TEXT NOT NULL);
         INSERT INTO vulnerabilities (id, affected_package, purl, severity)
            VALUES ('SERDE-1', 'serde', 'pkg:cargo/serde', 'HIGH'),
                   ('SERDE-JSON-1', 'serde_json', 'pkg:cargo/serde_json', 'HIGH');",
    )
    .unwrap();
    let today = chrono_free_today();
    conn.execute(
        "INSERT INTO metadata (key, value) VALUES ('last_updated', ?1)",
        [today],
    )
    .unwrap();
}

/// Today's date as `YYYY-MM-DD`, from the system clock, so the 30-day check
/// of `scan --offline` passes without `--allow-stale`.
fn chrono_free_today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

fn user_version(path: &Path) -> i64 {
    rusqlite::Connection::open(path)
        .unwrap()
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap()
}

#[test]
fn db_info_reads_a_legacy_database_without_changing_it() {
    let env = Env::new();
    legacy_db(&env.db());
    env.bomscan()
        .args(["db", "info"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Schema version:    0"))
        .stdout(predicate::str::contains(
            "not recorded (database written before schema version 2)",
        ))
        .stdout(predicate::str::contains("Total records:     2"));
    assert_eq!(user_version(&env.db()), 0);
}

#[test]
fn db_import_refuses_a_newer_schema_and_keeps_the_cache() {
    let env = Env::new();
    legacy_db(&env.db());
    let before = fs::read(env.db()).unwrap();

    let newer = env.path("newer.db");
    legacy_db(&newer);
    rusqlite::Connection::open(&newer)
        .unwrap()
        .execute_batch("PRAGMA user_version = 99;")
        .unwrap();

    env.bomscan()
        .args(["db", "import"])
        .arg(&newer)
        .assert()
        .failure()
        .stderr(predicate::str::contains("schema version 99"));
    assert_eq!(fs::read(env.db()).unwrap(), before);
}

#[test]
fn offline_scan_matches_a_purl_to_its_own_package_only() {
    let env = Env::new();
    legacy_db(&env.db());
    let sbom = env.path("sbom.cdx.json");
    fs::write(
        &sbom,
        r#"{"bomFormat":"CycloneDX","specVersion":"1.5","version":1,"components":[
            {"type":"library","name":"serde","version":"1.0.0","purl":"pkg:cargo/serde@1.0.0"}]}"#,
    )
    .unwrap();

    let out = env
        .bomscan()
        .args(["scan", "--offline", "--format", "json"])
        .arg(&sbom)
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("SERDE-1"), "{stdout}");
    // A prefix match also returned the serde_json advisory.
    assert!(!stdout.contains("SERDE-JSON-1"), "{stdout}");
    assert_eq!(user_version(&env.db()), 0, "a scan must not migrate");
}

/// A one-component SBOM with `serde` 1.0.0.
fn serde_sbom(env: &Env) -> PathBuf {
    let sbom = env.path("sbom.cdx.json");
    fs::write(
        &sbom,
        r#"{"bomFormat":"CycloneDX","specVersion":"1.5","version":1,"components":[
            {"type":"library","name":"serde","version":"1.0.0","purl":"pkg:cargo/serde@1.0.0"}]}"#,
    )
    .unwrap();
    sbom
}

// Regression (0.3.8): `--db` was accepted and ignored; the scan always read
// ~/.bomscan/vuln.db.
#[test]
fn offline_scan_reads_the_database_given_with_db() {
    let env = Env::new();
    // The default database exists but knows nothing about serde.
    legacy_db(&env.db());
    rusqlite::Connection::open(env.db())
        .unwrap()
        .execute_batch("DELETE FROM vulnerabilities;")
        .unwrap();
    let other = env.path("other.db");
    legacy_db(&other);

    let out = env
        .bomscan()
        .args(["scan", "--offline", "--format", "json", "--db"])
        .arg(&other)
        .arg(serde_sbom(&env))
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("SERDE-1"), "{stdout}");
}

// The 30-day limit is checked on the database that is read.
#[test]
fn offline_scan_checks_the_age_of_the_db_database() {
    let env = Env::new();
    legacy_db(&env.db());
    let old = env.path("old.db");
    legacy_db(&old);
    rusqlite::Connection::open(&old)
        .unwrap()
        .execute_batch("UPDATE metadata SET value = '2020-01-01' WHERE key = 'last_updated';")
        .unwrap();

    env.bomscan()
        .args(["scan", "--offline", "--db"])
        .arg(&old)
        .arg(serde_sbom(&env))
        .assert()
        .code(2)
        .stderr(predicate::str::contains("days old"));
}

// Without --offline no database is read, so --db is a usage error, not a no-op.
#[test]
fn db_without_offline_is_rejected() {
    let env = Env::new();
    env.bomscan()
        .args(["scan", "--db"])
        .arg(env.path("any.db"))
        .arg(serde_sbom(&env))
        .assert()
        .code(2)
        .stderr(predicate::str::contains("--offline"));
}
