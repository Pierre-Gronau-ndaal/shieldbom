//! The `$HOME`-based entry points of the local vulnerability database:
//! `default_db_path`, `import`, `export`, `info`, `staleness_days` and the
//! offline lookup.
//!
//! They read `$HOME`, which is process-wide, so this file holds a single test:
//! no other test in this binary can see the changed variable.

use std::fs;
use std::path::Path;

use bomscan_core::db;
use bomscan_core::models::{Component, Severity, SourceFormat};

/// A database in the layout bomscan 0.3.8 and older wrote, updated today.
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
         INSERT INTO vulnerabilities (id, aliases, affected_package, purl, severity)
            VALUES ('SERDE-1', 'CVE-2099-0001', 'serde', 'pkg:cargo/serde', 'HIGH'),
                   ('SERDE-JSON-1', '', 'serde_json', 'pkg:cargo/serde_json', 'HIGH');",
    )
    .unwrap();
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    conn.execute(
        "INSERT INTO metadata (key, value) VALUES ('last_updated', ?1)",
        [today],
    )
    .unwrap();
}

fn serde_component() -> Component {
    Component {
        name: "serde".to_string(),
        version: "1.0.0".to_string(),
        supplier: None,
        cpe: None,
        purl: Some("pkg:cargo/serde@1.0.0".to_string()),
        licenses: vec![],
        hashes: vec![],
        source_format: SourceFormat::Unknown,
    }
}

#[test]
fn database_entry_points_use_home() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    fs::create_dir_all(&home).unwrap();
    std::env::set_var("HOME", &home);

    let db_path = home.join(".bomscan/vuln.db");
    assert_eq!(db::default_db_path().unwrap(), db_path);

    // Nothing installed yet.
    assert!(db::info().unwrap().contains("not initialized"));
    assert_eq!(db::staleness_days(), None);
    let missing = db::export(&tmp.path().join("out.db")).unwrap_err();
    assert!(missing.to_string().contains("not found"), "{missing}");
    let no_source = db::import(&tmp.path().join("nope.db")).unwrap_err();
    assert!(no_source.to_string().contains("Import file not found"));

    // Import installs the file into ~/.bomscan.
    let source = tmp.path().join("source.db");
    legacy_db(&source);
    let stats = db::import(&source).unwrap();
    assert_eq!(stats.total_records, 2);
    assert!(db_path.exists());

    assert!(db::info().unwrap().contains("Schema version:    0"));
    assert_eq!(db::staleness_days(), Some(0));

    // The offline lookup reads the installed file, through both entry points.
    let found = db::lookup_offline(&[serde_component()]).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].cve_id, "CVE-2099-0001");
    assert_eq!(found[0].severity, Severity::High);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let via_vuln = runtime
        .block_on(bomscan_core::vuln::match_offline(&[serde_component()]))
        .unwrap();
    assert_eq!(via_vuln.len(), 1);

    // Export copies it back out.
    let out = tmp.path().join("out.db");
    let exported = db::export(&out).unwrap();
    assert_eq!(exported.total_records, 2);
    assert_eq!(fs::read(&out).unwrap(), fs::read(&db_path).unwrap());
}
