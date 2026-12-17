//! End-to-end tests for the capability-based writes (`bomscan_core::capfs`):
//! `init`, `--badge`, `db export` and `db import`, run as the real binary with
//! a private `$HOME`.
//!
//! The escape cases follow cap-std 4.0.3's own tests (`..`, symlinks that
//! leave the directory), re-pointed at bomscan's commands.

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
        fs::create_dir(tmp.path().join("home")).unwrap();
        Self { tmp }
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.tmp.path().join(rel)
    }

    fn home(&self) -> PathBuf {
        self.path("home")
    }

    fn cache(&self) -> PathBuf {
        self.home().join(".bomscan")
    }

    fn bomscan(&self) -> Command {
        let mut cmd = Command::cargo_bin("bomscan").unwrap();
        cmd.env("HOME", self.home())
            .env_remove("BOMSCAN_NVD_API_KEY")
            .current_dir(self.tmp.path());
        cmd
    }
}

/// Write a minimal valid bomscan database with one record tagged `tag`.
fn make_db(path: &Path, tag: &str) {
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
         CREATE TABLE metadata (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
    )
    .unwrap();
    conn.execute(
        "INSERT INTO vulnerabilities (id, purl, severity) VALUES (?1, 'pkg:generic/x@1', 'HIGH')",
        [format!("TEST-{tag}")],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO metadata (key, value) VALUES ('last_updated', ?1)",
        [tag],
    )
    .unwrap();
}

fn cache_entries(env: &Env) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(env.cache())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

// --- db import ---------------------------------------------------------------

#[test]
fn db_import_creates_the_cache_and_installs_the_file() {
    let env = Env::new();
    make_db(&env.path("a.db"), "a");
    env.bomscan()
        .args(["db", "import", "a.db"])
        .assert()
        .success();
    assert_eq!(
        fs::read(env.cache().join("vuln.db")).unwrap(),
        fs::read(env.path("a.db")).unwrap()
    );
    assert_eq!(
        cache_entries(&env),
        ["vuln.db"],
        "no temporary file is left"
    );
}

#[test]
fn db_import_replaces_an_existing_cache() {
    let env = Env::new();
    make_db(&env.path("a.db"), "a");
    make_db(&env.path("b.db"), "b");
    env.bomscan()
        .args(["db", "import", "a.db"])
        .assert()
        .success();
    env.bomscan()
        .args(["db", "import", "b.db"])
        .assert()
        .success();
    assert_eq!(
        fs::read(env.cache().join("vuln.db")).unwrap(),
        fs::read(env.path("b.db")).unwrap()
    );
    assert_eq!(cache_entries(&env), ["vuln.db"]);
}

#[test]
fn db_import_of_an_invalid_file_keeps_the_existing_cache() {
    let env = Env::new();
    make_db(&env.path("a.db"), "a");
    env.bomscan()
        .args(["db", "import", "a.db"])
        .assert()
        .success();
    let before = fs::read(env.cache().join("vuln.db")).unwrap();

    fs::write(env.path("junk.db"), b"this is not a sqlite file").unwrap();
    env.bomscan()
        .args(["db", "import", "junk.db"])
        .assert()
        .failure();
    assert_eq!(fs::read(env.cache().join("vuln.db")).unwrap(), before);
    assert_eq!(cache_entries(&env), ["vuln.db"]);
}

#[cfg(unix)]
#[test]
fn db_import_follows_a_symlinked_cache_directory() {
    // A user may point ~/.bomscan at another disk; that stays supported.
    let env = Env::new();
    fs::create_dir(env.path("disk")).unwrap();
    std::os::unix::fs::symlink(env.path("disk"), env.cache()).unwrap();
    make_db(&env.path("a.db"), "a");
    env.bomscan()
        .args(["db", "import", "a.db"])
        .assert()
        .success();
    assert!(env.path("disk/vuln.db").is_file());
}

#[cfg(unix)]
#[test]
fn db_import_does_not_write_through_a_symlinked_vuln_db() {
    // vuln.db is replaced by a rename, so a symlink there is replaced, not
    // written through: the file it pointed to keeps its content.
    let env = Env::new();
    fs::create_dir(env.cache()).unwrap();
    fs::write(env.path("victim"), b"keep").unwrap();
    std::os::unix::fs::symlink(env.path("victim"), env.cache().join("vuln.db")).unwrap();
    make_db(&env.path("a.db"), "a");
    env.bomscan()
        .args(["db", "import", "a.db"])
        .assert()
        .success();
    assert_eq!(fs::read(env.path("victim")).unwrap(), b"keep");
    assert!(!fs::symlink_metadata(env.cache().join("vuln.db"))
        .unwrap()
        .file_type()
        .is_symlink());
}

// --- db export ---------------------------------------------------------------

fn env_with_cache() -> Env {
    let env = Env::new();
    make_db(&env.path("a.db"), "a");
    env.bomscan()
        .args(["db", "import", "a.db"])
        .assert()
        .success();
    env
}

#[test]
fn db_export_copies_the_cache() {
    let env = env_with_cache();
    fs::create_dir(env.path("out")).unwrap();
    env.bomscan()
        .args(["db", "export", "out/copy.db"])
        .assert()
        .success();
    assert_eq!(
        fs::read(env.path("out/copy.db")).unwrap(),
        fs::read(env.cache().join("vuln.db")).unwrap()
    );
}

#[test]
fn db_export_replaces_an_existing_file() {
    let env = env_with_cache();
    fs::write(env.path("copy.db"), vec![b'x'; 1 << 20]).unwrap();
    env.bomscan()
        .args(["db", "export", "copy.db"])
        .assert()
        .success();
    assert_eq!(
        fs::read(env.path("copy.db")).unwrap(),
        fs::read(env.cache().join("vuln.db")).unwrap()
    );
}

#[test]
fn db_export_to_a_path_without_a_file_name_fails() {
    let env = env_with_cache();
    for target in [".", "out/.", "out/..", "copy.db/"] {
        env.bomscan()
            .args(["db", "export", target])
            .assert()
            .failure()
            .stderr(predicate::str::contains("Failed to copy database"));
    }
}

#[test]
fn db_export_into_a_missing_directory_fails_without_creating_it() {
    let env = env_with_cache();
    env.bomscan()
        .args(["db", "export", "missing/copy.db"])
        .assert()
        .failure();
    assert!(!env.path("missing").exists());
}

#[cfg(unix)]
#[test]
fn db_export_refuses_a_symlink_out_of_the_target_directory() {
    let env = env_with_cache();
    fs::create_dir(env.path("out")).unwrap();
    fs::write(env.path("victim"), b"keep").unwrap();
    std::os::unix::fs::symlink(env.path("victim"), env.path("out/copy.db")).unwrap();
    env.bomscan()
        .args(["db", "export", "out/copy.db"])
        .assert()
        .failure();
    assert_eq!(fs::read(env.path("victim")).unwrap(), b"keep");
}

#[test]
fn db_export_without_a_cache_fails() {
    let env = Env::new();
    env.bomscan()
        .args(["db", "export", "copy.db"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found"));
    assert!(!env.path("copy.db").exists());
}

// --- --badge -----------------------------------------------------------------

fn sbom() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.cdx.json")
}

#[test]
fn badge_is_written_and_replaced() {
    let env = env_with_cache();
    fs::write(env.path("badge.svg"), b"old").unwrap();
    env.bomscan()
        .arg("scan")
        .arg(sbom())
        .args(["--offline", "--badge", "badge.svg"])
        .assert()
        .stderr(predicate::str::contains("Badge written to badge.svg"));
    let svg = fs::read_to_string(env.path("badge.svg")).unwrap();
    assert!(svg.starts_with("<svg"), "{svg}");
}

#[cfg(unix)]
#[test]
fn badge_refuses_a_symlink_out_of_its_directory() {
    let env = env_with_cache();
    fs::create_dir(env.path("out")).unwrap();
    fs::write(env.path("victim"), b"keep").unwrap();
    std::os::unix::fs::symlink(env.path("victim"), env.path("out/badge.svg")).unwrap();
    env.bomscan()
        .arg("scan")
        .arg(sbom())
        .args(["--offline", "--badge", "out/badge.svg"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Failed to write the badge"));
    assert_eq!(fs::read(env.path("victim")).unwrap(), b"keep");
}

#[test]
fn badge_to_a_directory_path_fails() {
    let env = env_with_cache();
    env.bomscan()
        .arg("scan")
        .arg(sbom())
        .args(["--offline", "--badge", "out/"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("does not name a file"));
}

// --- init --------------------------------------------------------------------

#[test]
fn init_writes_into_the_current_directory_only() {
    let env = Env::new();
    env.bomscan()
        .args(["init", "--ci", "github"])
        .assert()
        .success()
        .stderr(predicate::str::contains("Created: ./bomscan.toml"));
    assert!(env.path(".github/workflows/bomscan.yml").is_file());
    assert!(env.path("bomscan.toml").is_file());
}

#[test]
fn init_twice_without_force_keeps_the_first_files() {
    let env = Env::new();
    env.bomscan()
        .args(["init", "--ci", "none"])
        .assert()
        .success();
    fs::write(env.path("bomscan.toml"), b"edited").unwrap();
    env.bomscan()
        .args(["init", "--ci", "none"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("already exists. Use --force"));
    assert_eq!(fs::read(env.path("bomscan.toml")).unwrap(), b"edited");
}
