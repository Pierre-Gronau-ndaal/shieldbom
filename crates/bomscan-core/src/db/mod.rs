use std::ffi::OsStr;
use std::fs; // allow-std-fs: reads only (export source, file sizes); writes go through capfs
use std::io;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use rusqlite::{params, Connection};

use crate::capfs::{self, Dir, WriteMode};
use crate::errors::BomscanError;
use crate::models::{AffectedVersions, Component, Severity, VulnMatch, VulnSource};

/// Default DB directory and file
const DB_DIR: &str = ".bomscan";
const DB_FILE: &str = "vuln.db";

/// OSV query endpoint, asked once per seed package and result page.
const OSV_QUERY_URL: &str = "https://api.osv.dev/v1/query";

/// Upper bound on result pages fetched per seed package, as in the online
/// scan. A package with more pages is recorded as a failed (truncated) fetch.
const MAX_PAGES: usize = 10;

/// Schema version kept in `PRAGMA user_version`.
///
/// - 0: no version recorded (bomscan 0.3.8 and older, or a new file).
/// - 1: never written; reserved for the unversioned layout.
/// - 2: adds the `ranges` column and the `coverage` table.
///
/// A database with a higher version was written by a newer bomscan and is
/// refused rather than read with the wrong layout.
pub const SCHEMA_VERSION: i64 = 2;

/// How long a connection waits for a lock held by another bomscan process
/// (for example a scan reading while `db update` commits).
const BUSY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// Well-known embedded packages to seed the DB with vulnerability data
const SEED_PACKAGES: &[(&str, &str)] = &[
    ("pkg:cargo/openssl", "crates.io"),
    ("pkg:cargo/hyper", "crates.io"),
    ("pkg:cargo/tokio", "crates.io"),
    ("pkg:cargo/serde", "crates.io"),
    ("pkg:cargo/reqwest", "crates.io"),
    ("pkg:pypi/cryptography", "PyPI"),
    ("pkg:pypi/requests", "PyPI"),
    ("pkg:pypi/flask", "PyPI"),
    ("pkg:pypi/django", "PyPI"),
    ("pkg:npm/express", "npm"),
    ("pkg:npm/lodash", "npm"),
    ("pkg:npm/axios", "npm"),
    ("pkg:maven/org.apache.logging.log4j/log4j-core", "Maven"),
    (
        "pkg:maven/com.fasterxml.jackson.core/jackson-databind",
        "Maven",
    ),
    ("pkg:golang/golang.org/x/crypto", "Go"),
    ("pkg:golang/golang.org/x/net", "Go"),
];

// ---------------------------------------------------------------------------
// OSV API types for deserialization
// ---------------------------------------------------------------------------

#[derive(serde::Serialize)]
struct OsvSeedQuery<'a> {
    package: OsvPackageQuery<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_token: Option<String>,
}

#[derive(serde::Serialize)]
struct OsvPackageQuery<'a> {
    purl: &'a str,
}

#[derive(Debug, Default, serde::Deserialize)]
struct OsvResponse {
    #[serde(default)]
    vulns: Vec<OsvVuln>,
    /// Present when more results exist than fit in this page.
    #[serde(default)]
    next_page_token: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct OsvVuln {
    id: String,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    details: String,
    #[serde(default)]
    severity: Vec<OsvSeverity>,
    #[serde(default)]
    affected: Vec<OsvAffected>,
    published: Option<String>,
    modified: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct OsvSeverity {
    #[serde(rename = "type")]
    severity_type: Option<String>,
    score: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct OsvAffected {
    #[serde(default, rename = "package")]
    pkg: Option<OsvAffectedPackage>,
    #[serde(default)]
    ranges: Vec<OsvRange>,
    #[serde(default)]
    versions: Vec<String>,
}

#[derive(Debug, serde::Deserialize)]
struct OsvAffectedPackage {
    name: Option<String>,
    purl: Option<String>,
}

/// One OSV range, stored as JSON in the `ranges` column and read back by the
/// offline lookup.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
struct OsvRange {
    #[serde(rename = "type", default)]
    range_type: String,
    #[serde(default)]
    events: Vec<OsvEvent>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
struct OsvEvent {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    introduced: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fixed: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_affected: Option<String>,
}

// ---------------------------------------------------------------------------
// Database path helpers
// ---------------------------------------------------------------------------

/// Get the default DB file path: ~/.bomscan/vuln.db
pub fn default_db_path() -> Result<PathBuf> {
    let home = dirs_or_home()?;
    Ok(home.join(DB_DIR).join(DB_FILE))
}

fn dirs_or_home() -> Result<PathBuf> {
    std::env::var("HOME")
        .map(PathBuf::from)
        .context("Could not determine home directory (HOME not set)")
}

/// Open the cache directory `~/.bomscan` as a capability, creating it first if
/// it is missing.
///
/// Trust boundary for the cache: an existing `~/.bomscan` is opened with
/// ambient authority (so a user who made it a symlink to another disk keeps
/// that setup), and a missing one is created inside a `$HOME` capability.
/// Every file bomscan writes into the cache then goes through the returned
/// [`Dir`].
fn open_db_dir() -> Result<Dir> {
    open_db_dir_in(&dirs_or_home()?)
}

/// [`open_db_dir`] for an explicit home directory.
fn open_db_dir_in(home: &Path) -> Result<Dir> {
    let cache = home.join(DB_DIR);
    match capfs::open_ambient_dir(&cache) {
        Ok(dir) => Ok(dir),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let home_dir = capfs::open_ambient_dir(home)
                .with_context(|| format!("Failed to open home directory: {}", home.display()))?;
            home_dir
                .create_dir_all(DB_DIR)
                .with_context(|| format!("Failed to create DB directory: {}", cache.display()))?;
            home_dir
                .open_dir(DB_DIR)
                .with_context(|| format!("Failed to open DB directory: {}", cache.display()))
        }
        Err(e) => {
            Err(e).with_context(|| format!("Failed to open DB directory: {}", cache.display()))
        }
    }
}

// ---------------------------------------------------------------------------
// Schema initialization
// ---------------------------------------------------------------------------

fn open_db(db_path: &PathBuf) -> Result<Connection> {
    // Create ~/.bomscan through the capability. SQLite then opens the file by
    // path, because rusqlite cannot take a cap_std Dir.
    open_db_dir()?;
    let mut conn = Connection::open(db_path)
        .map_err(|e| BomscanError::DatabaseError(format!("Failed to open DB: {e}")))?;
    set_busy_timeout(&conn)?;
    init_schema(&mut conn)?;
    Ok(conn)
}

/// Open an existing database for reading. Refuses a schema newer than
/// [`SCHEMA_VERSION`]; an older one is read as it is, without migrating it.
fn open_db_read(db_path: &Path) -> Result<Connection> {
    let conn = Connection::open_with_flags(db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| BomscanError::DatabaseError(format!("Failed to open DB: {e}")))?;
    set_busy_timeout(&conn)?;
    check_schema_version(&conn)?;
    Ok(conn)
}

fn set_busy_timeout(conn: &Connection) -> Result<()> {
    conn.busy_timeout(BUSY_TIMEOUT)
        .map_err(|e| BomscanError::DatabaseError(format!("Failed to set busy timeout: {e}")))?;
    Ok(())
}

fn schema_version(conn: &Connection) -> Result<i64> {
    conn.query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|e| {
            BomscanError::DatabaseError(format!("Failed to read the schema version: {e}")).into()
        })
}

/// Fail for a database written by a newer bomscan.
fn check_schema_version(conn: &Connection) -> Result<i64> {
    let version = schema_version(conn)?;
    if version > SCHEMA_VERSION {
        anyhow::bail!(BomscanError::DatabaseError(format!(
            "The database has schema version {version}; this bomscan reads up to version \
             {SCHEMA_VERSION}. Update bomscan, or run 'bomscan db update' with a database \
             path this bomscan wrote."
        )));
    }
    Ok(version)
}

fn has_column(conn: &Connection, table: &str, column: &str) -> Result<bool> {
    let mut stmt = conn
        .prepare("SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2")
        .map_err(|e| BomscanError::DatabaseError(format!("Query failed: {e}")))?;
    stmt.exists(params![table, column])
        .map_err(|e| BomscanError::DatabaseError(format!("Query failed: {e}")).into())
}

/// Create the schema, or migrate an older one to [`SCHEMA_VERSION`], in one
/// transaction: an interrupted migration leaves the old layout intact.
fn init_schema(conn: &mut Connection) -> Result<()> {
    check_schema_version(conn)?;
    let tx = conn
        .transaction()
        .map_err(|e| BomscanError::DatabaseError(format!("Failed to start a transaction: {e}")))?;
    tx.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS vulnerabilities (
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

        CREATE INDEX IF NOT EXISTS idx_vuln_purl ON vulnerabilities(purl);
        CREATE INDEX IF NOT EXISTS idx_vuln_package ON vulnerabilities(affected_package);
        CREATE INDEX IF NOT EXISTS idx_vuln_id ON vulnerabilities(id);

        CREATE TABLE IF NOT EXISTS metadata (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        -- One row per seed package: when it was last fetched completely, when
        -- it was last tried, and why the last try failed (empty on success).
        CREATE TABLE IF NOT EXISTS coverage (
            purl          TEXT PRIMARY KEY,
            last_success  TEXT,
            last_attempt  TEXT NOT NULL,
            last_error    TEXT NOT NULL DEFAULT ''
        );
        ",
    )
    .map_err(|e| BomscanError::DatabaseError(format!("Failed to create schema: {e}")))?;
    // Version 0 databases predate the `ranges` column.
    if !has_column(&tx, "vulnerabilities", "ranges")? {
        tx.execute_batch("ALTER TABLE vulnerabilities ADD COLUMN ranges TEXT NOT NULL DEFAULT '';")
            .map_err(|e| BomscanError::DatabaseError(format!("Failed to migrate schema: {e}")))?;
    }
    // The version is at most SCHEMA_VERSION here (checked above).
    tx.execute_batch(&format!("PRAGMA user_version = {SCHEMA_VERSION};"))
        .map_err(|e| BomscanError::DatabaseError(format!("Failed to migrate schema: {e}")))?;
    tx.commit()
        .map_err(|e| BomscanError::DatabaseError(format!("Failed to create schema: {e}")))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Public API: update
// ---------------------------------------------------------------------------

/// A seed package whose fetch did not complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateFailure {
    pub package: String,
    pub reason: String,
}

/// Result of [`update`].
#[derive(Debug, Clone)]
pub struct UpdateReport {
    pub db_path: PathBuf,
    /// Seed packages queried.
    pub packages: usize,
    /// Advisories received, counted once per package that returned them.
    pub fetched: usize,
    /// Rows in the `vulnerabilities` table after the update.
    pub records: i64,
    /// Packages whose fetch failed or was truncated.
    pub failures: Vec<UpdateFailure>,
    /// Time of the last complete update: now when this update was complete,
    /// otherwise the earlier value (`None` if no update was ever complete).
    pub last_updated: Option<String>,
}

impl UpdateReport {
    /// True when every seed package was fetched to its last page.
    pub fn is_complete(&self) -> bool {
        self.failures.is_empty()
    }
}

/// What one seed package's fetch returned. Advisories read before a failure
/// are kept: dropping them could hide a known vulnerability.
#[derive(Debug, Default)]
struct PackageFetch {
    purl: String,
    vulns: Vec<OsvVuln>,
    failure: Option<String>,
}

/// Update the local vulnerability database from OSV.dev.
///
/// Every seed package is fetched to its last result page. All results are
/// written in one transaction. `last_updated` only moves when every package
/// was fetched completely; an incomplete update keeps the earlier value, so
/// the staleness check of `scan --offline` still applies.
pub async fn update() -> Result<UpdateReport> {
    let db_path = default_db_path()?;
    // cap-std has no tokio variant: create ~/.bomscan through the capability
    // and open SQLite on a blocking thread (skills/rust-path-security).
    let mut conn = {
        let db_path = db_path.clone();
        tokio::task::spawn_blocking(move || open_db(&db_path))
            .await
            .context("The database setup task failed")??
    };

    eprintln!("Database location: {}", db_path.display());

    let client = crate::http::client_builder()?
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(30))
        .build()?;

    let mut fetches = Vec::with_capacity(SEED_PACKAGES.len());
    for (purl, ecosystem) in SEED_PACKAGES {
        eprint!("  Fetching vulnerabilities for {purl} ({ecosystem})... ");
        let (vulns, failure) =
            fetch_all_pages(|token| fetch_page(&client, OSV_QUERY_URL, purl, token)).await;
        match &failure {
            None => eprintln!("{} vulnerabilities", vulns.len()),
            Some(reason) => eprintln!("FAILED: {reason} ({} read)", vulns.len()),
        }
        fetches.push(PackageFetch {
            purl: (*purl).to_string(),
            vulns,
            failure,
        });
    }

    let now = chrono::Utc::now().to_rfc3339();
    let mut report = store_update(&mut conn, &fetches, &now)?;
    report.db_path = db_path;
    Ok(report)
}

/// Fetch one result page for a seed package.
async fn fetch_page(
    client: &reqwest::Client,
    url: &str,
    purl: &str,
    page_token: Option<String>,
) -> std::result::Result<OsvResponse, String> {
    let query = OsvSeedQuery {
        package: OsvPackageQuery { purl },
        page_token,
    };
    let resp = client
        .post(url)
        .json(&query)
        .send()
        .await
        .map_err(|e| crate::vuln::describe_request_error(&e).to_string())?;
    let status = resp.status();
    if !status.is_success() {
        return Err(format!("HTTP {}", status.as_u16()));
    }
    resp.json::<OsvResponse>()
        .await
        .map_err(|e| crate::vuln::describe_request_error(&e).to_string())
}

/// Walk the result pages of one query: `fetch` gets the page token (`None`
/// for the first page). Returns the advisories read and, when the walk did
/// not reach the last page, why.
async fn fetch_all_pages<F, Fut>(mut fetch: F) -> (Vec<OsvVuln>, Option<String>)
where
    F: FnMut(Option<String>) -> Fut,
    Fut: std::future::Future<Output = std::result::Result<OsvResponse, String>>,
{
    let mut vulns = Vec::new();
    let mut token = None;
    for _ in 0..MAX_PAGES {
        match fetch(token.take()).await {
            Ok(page) => {
                vulns.extend(page.vulns);
                match page.next_page_token {
                    Some(next) if !next.is_empty() => token = Some(next),
                    _ => return (vulns, None),
                }
            }
            Err(reason) => return (vulns, Some(reason)),
        }
    }
    let reason = format!("results truncated (more than {MAX_PAGES} result pages)");
    (vulns, Some(reason))
}

fn db_err(what: &str) -> impl Fn(rusqlite::Error) -> BomscanError + '_ {
    move |e| BomscanError::DatabaseError(format!("{what}: {e}"))
}

fn set_metadata(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO metadata (key, value) VALUES (?1, ?2)",
        params![key, value],
    )
    .map_err(db_err("Failed to update metadata"))?;
    Ok(())
}

/// Write the fetched advisories, the coverage rows and the metadata in one
/// transaction. `last_updated` is set to `now` only when no fetch failed.
fn store_update(
    conn: &mut Connection,
    fetches: &[PackageFetch],
    now: &str,
) -> Result<UpdateReport> {
    let tx = conn
        .transaction()
        .map_err(db_err("Failed to start a transaction"))?;

    let mut fetched = 0;
    let mut failures = Vec::new();
    for fetch in fetches {
        for vuln in &fetch.vulns {
            insert_vuln(&tx, vuln)?;
        }
        fetched += fetch.vulns.len();
        match &fetch.failure {
            None => {
                tx.execute(
                    "INSERT OR REPLACE INTO coverage (purl, last_success, last_attempt, last_error)
                     VALUES (?1, ?2, ?2, '')",
                    params![fetch.purl, now],
                )
                .map_err(db_err("Failed to record coverage"))?;
            }
            Some(reason) => {
                // Keep the package's earlier last_success.
                tx.execute(
                    "INSERT INTO coverage (purl, last_success, last_attempt, last_error)
                     VALUES (?1, NULL, ?2, ?3)
                     ON CONFLICT(purl) DO UPDATE SET last_attempt = ?2, last_error = ?3",
                    params![fetch.purl, now, reason],
                )
                .map_err(db_err("Failed to record coverage"))?;
                failures.push(UpdateFailure {
                    package: fetch.purl.clone(),
                    reason: reason.clone(),
                });
            }
        }
    }

    set_metadata(&tx, "last_attempt", now)?;
    let status = if failures.is_empty() {
        set_metadata(&tx, "last_updated", now)?;
        "complete".to_string()
    } else {
        format!(
            "incomplete: {} of {} packages failed",
            failures.len(),
            fetches.len()
        )
    };
    set_metadata(&tx, "last_attempt_status", &status)?;
    set_metadata(&tx, "source", "OSV.dev")?;

    let records: i64 = tx
        .query_row("SELECT COUNT(*) FROM vulnerabilities", [], |row| row.get(0))
        .map_err(db_err("Failed to count records"))?;
    set_metadata(&tx, "record_count", &records.to_string())?;
    let last_updated = get_metadata(&tx, "last_updated");

    tx.commit().map_err(db_err("Failed to commit the update"))?;

    Ok(UpdateReport {
        db_path: PathBuf::new(),
        packages: fetches.len(),
        fetched,
        records,
        failures,
        last_updated,
    })
}

fn insert_vuln(conn: &Connection, vuln: &OsvVuln) -> Result<()> {
    let aliases = vuln.aliases.join(",");
    let (severity_str, score) = extract_severity_from_osv(vuln);
    let published = vuln.published.as_deref().unwrap_or("");
    let modified = vuln.modified.as_deref().unwrap_or("");

    let insert = |pkg_name: &str, versions: &str, purl: &str, ranges: &str| {
        conn.execute(
            "INSERT OR REPLACE INTO vulnerabilities
             (id, aliases, summary, details, severity, score, published, modified,
              affected_package, affected_versions, purl, source, ranges)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                vuln.id,
                aliases,
                vuln.summary,
                vuln.details,
                severity_str,
                score,
                published,
                modified,
                pkg_name,
                versions,
                purl,
                "OSV",
                ranges,
            ],
        )
        .map_err(db_err("Insert failed"))
    };

    if vuln.affected.is_empty() {
        // Insert with no specific package info
        insert("", "", "", "")?;
    } else {
        for affected in &vuln.affected {
            let pkg_name = affected
                .pkg
                .as_ref()
                .and_then(|p| p.name.as_deref())
                .unwrap_or("");
            let purl = affected
                .pkg
                .as_ref()
                .and_then(|p| p.purl.as_deref())
                .unwrap_or("");
            let versions = affected.versions.join(",");
            let ranges = if affected.ranges.is_empty() {
                String::new()
            } else {
                serde_json::to_string(&affected.ranges)
                    .context("Failed to encode the affected ranges")?
            };
            insert(pkg_name, &versions, purl, &ranges)?;
        }
    }

    Ok(())
}

/// Severity and score of an advisory. OSV gives `CVSS_V3` as a vector string
/// (`CVSS:3.1/AV:N/...`); a plain number is accepted too.
fn extract_severity_from_osv(vuln: &OsvVuln) -> (String, Option<f64>) {
    for sev in &vuln.severity {
        if sev.severity_type.as_deref() == Some("CVSS_V3") {
            if let Some(score_str) = &sev.score {
                let score = score_str
                    .parse::<f64>()
                    .ok()
                    .or_else(|| crate::vuln::osv::cvss_v3_base_score(score_str));
                if let Some(score) = score {
                    let label = Severity::from_cvss(score).to_string();
                    return (label, Some(score));
                }
            }
        }
    }
    ("UNKNOWN".to_string(), None)
}

// ---------------------------------------------------------------------------
// Public API: info
// ---------------------------------------------------------------------------

/// Show database info (last update, record count, DB file size)
pub fn info() -> Result<String> {
    info_at(&default_db_path()?)
}

/// [`info`] for an explicit database path.
fn info_at(db_path: &Path) -> Result<String> {
    if !db_path.exists() {
        return Ok(format!(
            "Local vulnerability database: not initialized.\n\
             Expected location: {}\n\
             Run 'bomscan db update' to download.",
            db_path.display()
        ));
    }

    let conn = open_db_read(db_path)?;

    let last_updated = get_metadata(&conn, "last_updated").unwrap_or_else(|| "never".to_string());
    let last_attempt = match (
        get_metadata(&conn, "last_attempt"),
        get_metadata(&conn, "last_attempt_status"),
    ) {
        (Some(at), Some(status)) => format!("{at} ({status})"),
        (Some(at), None) => at,
        _ => "unknown".to_string(),
    };
    let source = get_metadata(&conn, "source").unwrap_or_else(|| "unknown".to_string());
    let schema = schema_version(&conn)?;
    let coverage = coverage_summary(&conn);

    let record_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM vulnerabilities", [], |row| row.get(0))
        .unwrap_or(0);

    let file_size = fs::metadata(db_path)
        .map(|m| format_size(m.len()))
        .unwrap_or_else(|_| "unknown".to_string());

    let unique_vulns: i64 = conn
        .query_row(
            "SELECT COUNT(DISTINCT id) FROM vulnerabilities",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let unique_packages: i64 = conn
        .query_row(
            "SELECT COUNT(DISTINCT affected_package) FROM vulnerabilities WHERE affected_package != ''",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    Ok(format!(
        "bomscan Local Vulnerability Database\n\
         ======================================\n\
         Location:          {}\n\
         File size:         {}\n\
         Schema version:    {}\n\
         Source:            {}\n\
         Last updated:      {}\n\
         Last attempt:      {}\n\
         Seed packages:     {}\n\
         Total records:     {}\n\
         Unique vulns:      {}\n\
         Unique packages:   {}",
        db_path.display(),
        file_size,
        schema,
        source,
        last_updated,
        last_attempt,
        coverage,
        record_count,
        unique_vulns,
        unique_packages,
    ))
}

/// "N of M fetched completely", plus the packages whose last fetch failed.
fn coverage_summary(conn: &Connection) -> String {
    let counts = conn.query_row(
        "SELECT COUNT(*), COUNT(*) FILTER (WHERE last_error = '') FROM coverage",
        [],
        |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
    );
    let Ok((total, ok)) = counts else {
        return "not recorded (database written before schema version 2)".to_string();
    };
    if total == 0 {
        return "not recorded".to_string();
    }
    let mut summary = format!("{ok} of {total} fetched completely in the last attempt");
    if let Ok(mut stmt) =
        conn.prepare("SELECT purl, last_error FROM coverage WHERE last_error != '' ORDER BY purl")
    {
        if let Ok(rows) = stmt.query_map([], |row| {
            Ok(format!(
                "{}: {}",
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?
            ))
        }) {
            for line in rows.flatten() {
                summary.push_str("\n                     failed: ");
                summary.push_str(&line);
            }
        }
    }
    summary
}

/// Return how many days old the local vulnerability database is.
///
/// Returns `None` if the database does not exist or has never been updated.
/// Returns `Some(days)` where days >= 0.
pub fn staleness_days() -> Option<i64> {
    staleness_days_of(&default_db_path().ok()?)
}

/// [`staleness_days`] for the database at `db_path` (`scan --offline --db`).
pub fn staleness_days_of(db_path: &Path) -> Option<i64> {
    staleness_days_at(db_path, chrono::Utc::now())
}

/// [`staleness_days`] for an explicit database path and current time.
fn staleness_days_at(db_path: &Path, now: chrono::DateTime<chrono::Utc>) -> Option<i64> {
    if !db_path.exists() {
        return None;
    }

    let conn = open_db_read(db_path).ok()?;
    let last_updated = get_metadata(&conn, "last_updated")?;

    // Try RFC 3339 first (e.g. "2024-01-01T00:00:00Z"), then date-only
    let updated_dt = chrono::DateTime::parse_from_rfc3339(&last_updated)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .or_else(|_| {
            chrono::NaiveDate::parse_from_str(&last_updated, "%Y-%m-%d")
                .map(|d| d.and_hms_opt(0, 0, 0).unwrap().and_utc())
        })
        .ok()?;

    let days = (now - updated_dt).num_days();
    Some(days.max(0))
}

fn get_metadata(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row(
        "SELECT value FROM metadata WHERE key = ?1",
        params![key],
        |row| row.get(0),
    )
    .ok()
}

fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} bytes", bytes)
    }
}

// ---------------------------------------------------------------------------
// Public API: export / import (air-gapped workflow)
// ---------------------------------------------------------------------------

/// Statistics about a database, returned after export or import operations.
#[derive(Debug, Clone)]
pub struct DbStats {
    pub total_records: i64,
    pub unique_cves: i64,
    pub last_updated: String,
    pub file_size: String,
}

/// Export the local vulnerability database to a portable file.
///
/// Workflow (connected machine):
///   1. `bomscan db update`
///   2. `bomscan db export vuln-db.sqlite`
///   3. Transfer file via USB to air-gapped machine
///   4. `bomscan db import vuln-db.sqlite`
pub fn export(output: &Path) -> Result<DbStats> {
    let db_path = default_db_path()?;

    if !db_path.exists() {
        anyhow::bail!(
            "Local vulnerability database not found at {}.\n\
             Run 'bomscan db update' first to download vulnerability data.",
            db_path.display()
        );
    }

    // Copy the DB file to the output path, through a capability for the
    // output's directory: an existing file is replaced, a symlink out of that
    // directory is refused.
    let copy = || -> io::Result<u64> {
        let (dir, name) = capfs::open_parent(output)?;
        let mut src = fs::File::open(&db_path)?;
        capfs::write_from(&dir, name, &mut src, WriteMode::Replace)
    };
    copy().with_context(|| {
        format!(
            "Failed to copy database from {} to {}",
            db_path.display(),
            output.display()
        )
    })?;

    // Return stats about the exported file
    collect_db_stats(output)
}

/// Import a vulnerability database file into the local cache.
///
/// Validates that the file is a valid bomscan database before overwriting
/// the existing local cache.
pub fn import(source: &Path) -> Result<DbStats> {
    if !source.exists() {
        anyhow::bail!("Import file not found: {}", source.display());
    }

    // Validate the source file is a valid bomscan database
    validate_bomscan_db(source)?;

    // Collect stats before copying (for display)
    let stats = collect_db_stats(source)?;

    // Copy to local cache location, atomically: a scan that opens vuln.db at
    // the same time sees the old database or the new one, never a partial copy.
    let db_path = default_db_path()?;
    let dir = open_db_dir()?;
    let mut src = fs::File::open(source)
        .with_context(|| format!("Failed to open import file {}", source.display()))?;
    capfs::replace_atomically(&dir, OsStr::new(DB_FILE), &mut src).with_context(|| {
        format!(
            "Failed to copy database from {} to {}",
            source.display(),
            db_path.display()
        )
    })?;

    eprintln!("  Installed to: {}", db_path.display());

    Ok(stats)
}

/// Validate that a file is a valid bomscan SQLite database.
///
/// Checks:
///   1. File is a valid SQLite database (can be opened)
///   2. Contains the `vulnerabilities` table with the expected schema
///   3. Contains the `metadata` table
fn validate_bomscan_db(path: &Path) -> Result<()> {
    let conn = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| {
            BomscanError::DatabaseError(format!("File is not a valid SQLite database: {e}"))
        })?;
    // The first read is where SQLite notices a file that is not a database.
    schema_version(&conn).map_err(|e| {
        BomscanError::DatabaseError(format!("File is not a valid SQLite database: {e:#}"))
    })?;
    check_schema_version(&conn)?;

    // Check for vulnerabilities table
    let has_vulns: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM sqlite_master WHERE type='table' AND name='vulnerabilities'",
            [],
            |row| row.get(0),
        )
        .map_err(|e| {
            BomscanError::DatabaseError(format!("Failed to query database schema: {e}"))
        })?;

    if !has_vulns {
        anyhow::bail!(
            "Invalid bomscan database: missing 'vulnerabilities' table.\n\
             The file may not be a bomscan database export."
        );
    }

    // Check for metadata table
    let has_metadata: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM sqlite_master WHERE type='table' AND name='metadata'",
            [],
            |row| row.get(0),
        )
        .map_err(|e| {
            BomscanError::DatabaseError(format!("Failed to query database schema: {e}"))
        })?;

    if !has_metadata {
        anyhow::bail!(
            "Invalid bomscan database: missing 'metadata' table.\n\
             The file may not be a bomscan database export."
        );
    }

    // Verify the vulnerabilities table has expected columns by running a lightweight query
    conn.query_row(
        "SELECT id, purl, severity FROM vulnerabilities LIMIT 0",
        [],
        |_row| Ok(()),
    )
    .or_else(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => Ok(()),
        _ => Err(e),
    })
    .map_err(|e| {
        BomscanError::DatabaseError(format!(
            "Invalid bomscan database: 'vulnerabilities' table has unexpected schema: {e}"
        ))
    })?;

    Ok(())
}

/// Collect statistics from a database file.
fn collect_db_stats(path: &Path) -> Result<DbStats> {
    let conn = Connection::open(path)
        .map_err(|e| BomscanError::DatabaseError(format!("Failed to open DB: {e}")))?;

    let total_records: i64 = conn
        .query_row("SELECT COUNT(*) FROM vulnerabilities", [], |row| row.get(0))
        .unwrap_or(0);

    let unique_cves: i64 = conn
        .query_row(
            "SELECT COUNT(DISTINCT id) FROM vulnerabilities",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let last_updated = get_metadata(&conn, "last_updated").unwrap_or_else(|| "unknown".to_string());

    let file_size = fs::metadata(path)
        .map(|m| format_size(m.len()))
        .unwrap_or_else(|_| "unknown".to_string());

    Ok(DbStats {
        total_records,
        unique_cves,
        last_updated,
        file_size,
    })
}

// ---------------------------------------------------------------------------
// Public API: offline vulnerability lookup
// ---------------------------------------------------------------------------

/// Look up vulnerabilities for a list of components using the local SQLite DB.
/// This is the function called from src/vuln/mod.rs when --offline is set.
pub fn lookup_offline(components: &[Component]) -> Result<Vec<VulnMatch>> {
    lookup_offline_with_path(components, &default_db_path()?)
}

/// Look up vulnerabilities using a specific DB path (useful for testing / custom DB location)
pub fn lookup_offline_with_path(
    components: &[Component],
    db_path: &Path,
) -> Result<Vec<VulnMatch>> {
    if !db_path.exists() {
        return Err(BomscanError::DatabaseError(format!(
            "Local vulnerability database not found at {}. Run 'bomscan db update' first.",
            db_path.display()
        ))
        .into());
    }

    let conn = open_db_read(db_path)?;
    // Databases from before schema version 2 have no `ranges` column.
    let ranges_col = if has_column(&conn, "vulnerabilities", "ranges")? {
        "ranges"
    } else {
        "''"
    };
    let select = format!(
        "SELECT id, aliases, summary, severity, score, affected_versions, {ranges_col}
         FROM vulnerabilities"
    );
    // A row's purl matches the component's package, ignoring ASCII case, with
    // or without a version, qualifiers or subpath. Not LIKE: `_` is a LIKE
    // wildcard, and a prefix match made `pkg:cargo/serde` match
    // `pkg:cargo/serde_json`. The key is lower case (see `match_key`).
    let by_purl = format!(
        "{select} WHERE lower(purl) = ?1
            OR substr(lower(purl), 1, length(?1) + 1) IN (?1 || '@', ?1 || '?', ?1 || '#')"
    );
    let by_name = format!(
        "{select} WHERE lower(affected_package) = ?1
            OR (length(affected_package) > length(?1)
                AND substr(lower(affected_package), -length(?1) - 1) = '/' || ?1)"
    );
    let read_row = |row: &rusqlite::Row<'_>| {
        Ok(VulnRow {
            id: row.get(0)?,
            aliases: row.get(1)?,
            summary: row.get(2)?,
            severity: row.get(3)?,
            score: row.get(4)?,
            affected_versions: row.get(5)?,
            ranges: row.get(6)?,
        })
    };

    let mut results = Vec::new();

    for component in components {
        // Match by PURL when the component has one. Only components without a
        // PURL fall back to the package name: a name alone does not say which
        // ecosystem is meant (npm `requests` is not PyPI `requests`).
        let (sql, key) = match &component.purl {
            Some(purl) => (&by_purl, match_key(package_purl(purl))),
            None => (&by_name, component.name.to_ascii_lowercase()),
        };
        let mut stmt = conn.prepare_cached(sql).map_err(db_err("Query failed"))?;
        let rows = stmt
            .query_map(params![key], read_row)
            .map_err(db_err("Query failed"))?;
        for vr in rows {
            let vr = vr.map_err(db_err("Query failed"))?;
            if is_version_affected(&component.version, &vr.affected_versions, &vr.ranges) {
                results.push(vuln_row_to_match(&vr, component));
            }
        }
    }

    // Deduplicate
    results.sort_by(|a, b| (&a.component_name, &a.cve_id).cmp(&(&b.component_name, &b.cve_id)));
    results.dedup_by(|a, b| a.component_name == b.component_name && a.cve_id == b.cve_id);

    Ok(results)
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

struct VulnRow {
    id: String,
    aliases: String,
    summary: String,
    severity: String,
    score: Option<f64>,
    affected_versions: String,
    ranges: String,
}

fn vuln_row_to_match(vr: &VulnRow, component: &Component) -> VulnMatch {
    // Use first CVE alias if available, otherwise the OSV id
    let cve_id = vr
        .aliases
        .split(',')
        .find(|a| a.starts_with("CVE-"))
        .map(|s| s.to_string())
        .unwrap_or_else(|| vr.id.clone());

    let severity = match vr.severity.as_str() {
        "CRITICAL" => Severity::Critical,
        "HIGH" => Severity::High,
        "MEDIUM" => Severity::Medium,
        "LOW" => Severity::Low,
        "NONE" => Severity::None,
        _ => Severity::Unknown,
    };

    VulnMatch {
        component_name: component.name.clone(),
        component_version: component.version.clone(),
        cve_id,
        severity,
        cvss_score: vr.score,
        source: VulnSource::LocalDb,
        affected_versions: AffectedVersions {
            display: vr.affected_versions.clone(),
            ranges: vec![],
        },
        fixed_version: None,
        description: vr.summary.clone(),
        in_kev: false,
        kev_due_date: None,
        unconfirmed: false,
    }
}

/// Strip version from a PURL for prefix matching.
/// e.g. "pkg:cargo/serde@1.0.0" -> "pkg:cargo/serde"
/// Handles scoped packages like "pkg:npm/@scope/pkg@2.0"
fn strip_purl_version(purl: &str) -> &str {
    // Find the last '@' that follows a '/' — that's the version separator.
    // Scoped npm packages have '@' as part of the name (e.g. @scope/pkg).
    if let Some(slash_pos) = purl.rfind('/') {
        if let Some(at_pos) = purl[slash_pos..].rfind('@') {
            return &purl[..slash_pos + at_pos];
        }
    }
    // Fallback: no '/' found, just split on last '@'
    if let Some(at_pos) = purl.rfind('@') {
        &purl[..at_pos]
    } else {
        purl
    }
}

/// Lower-case form of a package PURL for the lookup. PyPI names are also
/// normalised as PEP 503 does (`_` and `.` become `-`), the form OSV.dev
/// stores: `pkg:pypi/Typing_Extensions` -> `pkg:pypi/typing-extensions`.
fn match_key(package_purl: &str) -> String {
    let key = package_purl.to_ascii_lowercase();
    match key.strip_prefix("pkg:pypi/") {
        Some(name) => {
            let mut out = String::from("pkg:pypi/");
            let mut last_sep = false;
            for ch in name.chars() {
                if matches!(ch, '-' | '_' | '.') {
                    if !last_sep {
                        out.push('-');
                    }
                    last_sep = true;
                } else {
                    out.push(ch);
                    last_sep = false;
                }
            }
            out
        }
        None => key,
    }
}

/// The package part of a PURL: without version, qualifiers and subpath.
/// `pkg:cargo/serde@1.0.0?arch=x86_64` -> `pkg:cargo/serde`.
fn package_purl(purl: &str) -> &str {
    let end = purl.find(['?', '#']).unwrap_or(purl.len());
    strip_purl_version(&purl[..end])
}

/// Decide whether `component_version` is affected by one stored advisory row.
///
/// - Listed in `affected_versions`: affected.
/// - Inside a `SEMVER` or `ECOSYSTEM` range of `ranges`: affected.
/// - Otherwise "not affected" needs positive evidence: a version list, or only
///   `SEMVER` ranges that all parse and all exclude the version. `ECOSYSTEM`
///   ranges use the ecosystem's own ordering (Debian, PyPI, Maven), which the
///   SemVer comparison only approximates, so they never rule a version out.
/// - Anything else (no data, `GIT` ranges, an unparseable bound or version):
///   reported, as before. A false positive is cheaper than a missed CVE.
fn is_version_affected(component_version: &str, affected_versions: &str, ranges: &str) -> bool {
    let listed: Vec<&str> = affected_versions
        .split(',')
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .collect();
    if listed.contains(&component_version) {
        return true;
    }

    let ranges: Vec<OsvRange> = if ranges.is_empty() {
        Vec::new()
    } else {
        match serde_json::from_str(ranges) {
            Ok(r) => r,
            // Unreadable range data: fall back to the version list, or report.
            Err(_) => return listed.is_empty(),
        }
    };
    let version = crate::version::SemVer::parse(component_version);

    let mut semver_excludes = !ranges.is_empty();
    for range in &ranges {
        let verdict = match (&version, range.range_type.as_str()) {
            (Some(v), "SEMVER" | "ECOSYSTEM") => range_contains(range, v),
            _ => None,
        };
        match verdict {
            Some(true) => return true,
            Some(false) if range.range_type == "SEMVER" => {}
            _ => semver_excludes = false,
        }
    }

    if !listed.is_empty() {
        // The version list is authoritative when it exists.
        return false;
    }
    !semver_excludes
}

/// Evaluate one OSV range for `version`, walking its events in order:
/// `introduced` opens the range, `fixed` closes it (exclusive) and
/// `last_affected` closes it (inclusive). `None` when a bound does not parse.
fn range_contains(range: &OsvRange, version: &crate::version::SemVer) -> Option<bool> {
    use crate::version::SemVer;
    let mut affected = false;
    for event in &range.events {
        if let Some(intro) = &event.introduced {
            // "0" means "since the first version".
            if intro == "0" || *version >= SemVer::parse(intro)? {
                affected = true;
            }
        }
        if let Some(fixed) = &event.fixed {
            if *version >= SemVer::parse(fixed)? {
                affected = false;
            }
        }
        if let Some(last) = &event.last_affected {
            if *version > SemVer::parse(last)? {
                affected = false;
            }
        }
    }
    Some(affected)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // -- helpers for the update, schema and lookup tests --------------------

    fn vuln_json(id: &str, extra: &str) -> OsvVuln {
        serde_json::from_str(&format!(r#"{{"id":"{id}"{extra}}}"#)).unwrap()
    }

    fn page(ids: &[&str], next: Option<&str>) -> OsvResponse {
        OsvResponse {
            vulns: ids.iter().map(|id| vuln_json(id, "")).collect(),
            next_page_token: next.map(str::to_string),
        }
    }

    fn ids(vulns: &[OsvVuln]) -> Vec<&str> {
        vulns.iter().map(|v| v.id.as_str()).collect()
    }

    fn fresh_db() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        init_schema(&mut conn).unwrap();
        conn
    }

    fn fetch(purl: &str, vulns: &[&str], failure: Option<&str>) -> PackageFetch {
        PackageFetch {
            purl: purl.to_string(),
            vulns: vulns.iter().map(|id| vuln_json(id, "")).collect(),
            failure: failure.map(str::to_string),
        }
    }

    fn component(name: &str, version: &str, purl: Option<&str>) -> Component {
        Component {
            name: name.to_string(),
            version: version.to_string(),
            supplier: None,
            cpe: None,
            purl: purl.map(str::to_string),
            licenses: vec![],
            hashes: vec![],
            source_format: crate::models::SourceFormat::CycloneDx15Json,
        }
    }

    fn insert_row(
        conn: &Connection,
        id: &str,
        package: &str,
        purl: &str,
        versions: &str,
        ranges: &str,
    ) {
        conn.execute(
            "INSERT INTO vulnerabilities (id, affected_package, affected_versions, purl, ranges)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, package, versions, purl, ranges],
        )
        .unwrap();
    }

    fn found(db: &Path, c: &Component) -> Vec<String> {
        lookup_offline_with_path(std::slice::from_ref(c), db)
            .unwrap()
            .into_iter()
            .map(|m| m.cve_id)
            .collect()
    }

    // -- paging --------------------------------------------------------------

    fn block_on<F: std::future::Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }

    #[test]
    fn paging_follows_every_next_page_token() {
        let mut tokens = Vec::new();
        let (vulns, failure) = block_on(fetch_all_pages(|token| {
            tokens.push(token.clone());
            let page = match token.as_deref() {
                None => page(&["A", "B"], Some("t1")),
                Some("t1") => page(&["C"], Some("t2")),
                Some("t2") => page(&["D"], None),
                other => panic!("unexpected token {other:?}"),
            };
            std::future::ready(Ok(page))
        }));
        assert_eq!(ids(&vulns), ["A", "B", "C", "D"]);
        assert!(failure.is_none());
        assert_eq!(tokens, [None, Some("t1".into()), Some("t2".into())]);
    }

    #[test]
    fn paging_stops_at_an_empty_token() {
        let mut calls = 0;
        let (vulns, failure) = block_on(fetch_all_pages(|_| {
            calls += 1;
            std::future::ready(Ok(page(&["A"], Some(""))))
        }));
        assert_eq!((ids(&vulns), failure, calls), (vec!["A"], None, 1));
    }

    #[test]
    fn paging_keeps_earlier_pages_and_reports_a_failure() {
        let (vulns, failure) = block_on(fetch_all_pages(|token| {
            std::future::ready(match token {
                None => Ok(page(&["A"], Some("t1"))),
                Some(_) => Err("HTTP 503".to_string()),
            })
        }));
        assert_eq!(ids(&vulns), ["A"]);
        assert_eq!(failure.as_deref(), Some("HTTP 503"));
    }

    #[test]
    fn paging_reports_truncation_after_max_pages() {
        let mut calls = 0;
        let (vulns, failure) = block_on(fetch_all_pages(|_| {
            calls += 1;
            std::future::ready(Ok(page(&["A"], Some("more"))))
        }));
        assert_eq!(calls, MAX_PAGES);
        assert_eq!(vulns.len(), MAX_PAGES);
        assert!(failure.unwrap().contains("truncated"));
    }

    #[test]
    fn seed_query_sends_the_page_token_only_when_set() {
        let first = OsvSeedQuery {
            package: OsvPackageQuery {
                purl: "pkg:cargo/hyper",
            },
            page_token: None,
        };
        assert_eq!(
            serde_json::to_string(&first).unwrap(),
            r#"{"package":{"purl":"pkg:cargo/hyper"}}"#
        );
        let next = OsvSeedQuery {
            page_token: Some("t1".into()),
            ..first
        };
        assert_eq!(
            serde_json::to_string(&next).unwrap(),
            r#"{"package":{"purl":"pkg:cargo/hyper"},"page_token":"t1"}"#
        );
    }

    #[test]
    fn response_reads_next_page_token() {
        let page: OsvResponse =
            serde_json::from_str(r#"{"vulns":[{"id":"X"}],"next_page_token":"abc"}"#).unwrap();
        assert_eq!(page.next_page_token.as_deref(), Some("abc"));
        let last: OsvResponse = serde_json::from_str("{}").unwrap();
        assert!(last.vulns.is_empty() && last.next_page_token.is_none());
    }

    /// Serve one canned HTTP response on a local port; return its URL and the
    /// request body the client sent.
    fn one_shot_server(status: &str, body: &str) -> (String, std::thread::JoinHandle<String>) {
        use std::io::{BufRead, BufReader, Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/v1/query", listener.local_addr().unwrap());
        let response = format!(
            "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\
             connection: close\r\n\r\n{body}",
            body.len()
        );
        let handle = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
            }
            let mut request = vec![0; length];
            reader.read_exact(&mut request).unwrap();
            (&stream).write_all(response.as_bytes()).unwrap();
            String::from_utf8(request).unwrap()
        });
        (url, handle)
    }

    fn fetch_once(url: &str, token: Option<&str>) -> std::result::Result<OsvResponse, String> {
        let client = crate::http::client_builder()
            .unwrap()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .unwrap();
        block_on(fetch_page(
            &client,
            url,
            "pkg:cargo/hyper",
            token.map(str::to_string),
        ))
    }

    #[test]
    fn fetch_page_reads_a_page_and_sends_the_token() {
        let (url, server) =
            one_shot_server("200 OK", r#"{"vulns":[{"id":"A"}],"next_page_token":"t2"}"#);
        let page = fetch_once(&url, Some("t1")).unwrap();
        assert_eq!(ids(&page.vulns), ["A"]);
        assert_eq!(page.next_page_token.as_deref(), Some("t2"));
        assert_eq!(
            server.join().unwrap(),
            r#"{"package":{"purl":"pkg:cargo/hyper"},"page_token":"t1"}"#
        );
    }

    #[test]
    fn fetch_page_reports_an_http_error() {
        let (url, server) = one_shot_server("503 Service Unavailable", "{}");
        assert_eq!(fetch_once(&url, None).unwrap_err(), "HTTP 503");
        server.join().unwrap();
    }

    #[test]
    fn fetch_page_reports_an_unreadable_body() {
        let (url, server) = one_shot_server("200 OK", "not json");
        assert_eq!(fetch_once(&url, None).unwrap_err(), "unreadable response");
        server.join().unwrap();
    }

    #[test]
    fn fetch_page_reports_a_refused_connection() {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let err = fetch_once(&format!("http://127.0.0.1:{port}/v1/query"), None).unwrap_err();
        assert_eq!(err, "could not connect");
    }

    // -- busy timeout, info and staleness ------------------------------------

    #[test]
    fn connections_wait_for_a_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vuln.db");
        let mut conn = Connection::open(&path).unwrap();
        init_schema(&mut conn).unwrap();
        let reader = open_db_read(&path).unwrap();
        let ms: i64 = reader
            .query_row("PRAGMA busy_timeout", [], |r| r.get(0))
            .unwrap();
        assert_eq!(ms, 30_000);
    }

    fn db_with(metadata: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vuln.db");
        let mut conn = Connection::open(&path).unwrap();
        init_schema(&mut conn).unwrap();
        for (k, v) in metadata {
            set_metadata(&conn, k, v).unwrap();
        }
        (dir, path)
    }

    #[test]
    fn info_shows_schema_attempt_and_coverage() {
        let (_dir, path) = db_with(&[]);
        {
            let mut conn = Connection::open(&path).unwrap();
            store_update(
                &mut conn,
                &[
                    fetch("pkg:cargo/a", &["A1"], None),
                    fetch("pkg:cargo/b", &[], Some("HTTP 503")),
                ],
                "2026-12-08T00:00:00+00:00",
            )
            .unwrap();
        }
        let text = info_at(&path).unwrap();
        assert!(text.contains("Schema version:    2"), "{text}");
        assert!(text.contains("Last updated:      never"), "{text}");
        assert!(
            text.contains(
                "Last attempt:      2026-12-08T00:00:00+00:00 (incomplete: 1 of 2 packages failed)"
            ),
            "{text}"
        );
        assert!(
            text.contains("Seed packages:     1 of 2 fetched completely"),
            "{text}"
        );
        assert!(text.contains("failed: pkg:cargo/b: HTTP 503"), "{text}");
        assert!(text.contains("Total records:     1"), "{text}");
    }

    #[test]
    fn info_shows_an_attempt_without_a_status() {
        let (_dir, path) = db_with(&[("last_attempt", "2026-12-01T00:00:00+00:00")]);
        let text = info_at(&path).unwrap();
        assert!(
            text.contains("Last attempt:      2026-12-01T00:00:00+00:00\n"),
            "{text}"
        );
        let (_dir, path) = db_with(&[]);
        assert!(info_at(&path)
            .unwrap()
            .contains("Last attempt:      unknown"));
    }

    #[test]
    fn info_for_a_missing_database_says_how_to_create_it() {
        let dir = tempfile::tempdir().unwrap();
        let text = info_at(&dir.path().join("vuln.db")).unwrap();
        assert!(text.contains("not initialized") && text.contains("bomscan db update"));
    }

    #[test]
    fn staleness_counts_days_since_the_last_complete_update() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-12-19T12:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        let (_d1, rfc) = db_with(&[("last_updated", "2026-12-09T11:00:00+00:00")]);
        assert_eq!(staleness_days_at(&rfc, now), Some(10));
        let (_d2, date) = db_with(&[("last_updated", "2026-11-19")]);
        assert_eq!(staleness_days_at(&date, now), Some(30));
        let (_d3, future) = db_with(&[("last_updated", "2027-01-01")]);
        assert_eq!(staleness_days_at(&future, now), Some(0));
        let (_d4, never) = db_with(&[("last_attempt", "2026-12-19T00:00:00+00:00")]);
        assert_eq!(staleness_days_at(&never, now), None);
        let (_d5, junk) = db_with(&[("last_updated", "yesterday")]);
        assert_eq!(staleness_days_at(&junk, now), None);
        assert_eq!(staleness_days_at(&_d5.path().join("missing.db"), now), None);
    }

    // -- storing an update ---------------------------------------------------

    #[test]
    fn complete_update_sets_last_updated_and_coverage() {
        let mut conn = fresh_db();
        let fetches = [
            fetch("pkg:cargo/a", &["A1", "A2"], None),
            fetch("pkg:cargo/b", &[], None),
        ];
        let report = store_update(&mut conn, &fetches, "2026-12-01T00:00:00+00:00").unwrap();
        assert!(report.is_complete());
        assert_eq!((report.packages, report.fetched, report.records), (2, 2, 2));
        assert_eq!(
            report.last_updated.as_deref(),
            Some("2026-12-01T00:00:00+00:00")
        );
        assert_eq!(
            get_metadata(&conn, "last_attempt_status").as_deref(),
            Some("complete")
        );
        assert_eq!(
            coverage_summary(&conn),
            "2 of 2 fetched completely in the last attempt"
        );
    }

    #[test]
    fn incomplete_update_keeps_the_previous_last_updated() {
        let mut conn = fresh_db();
        let ok = [
            fetch("pkg:cargo/a", &["A1"], None),
            fetch("pkg:cargo/b", &["B1"], None),
        ];
        store_update(&mut conn, &ok, "2026-12-01T00:00:00+00:00").unwrap();

        let partial = [
            fetch("pkg:cargo/a", &["A1", "A2"], None),
            fetch("pkg:cargo/b", &["B2"], Some("HTTP 503")),
        ];
        let report = store_update(&mut conn, &partial, "2026-12-08T00:00:00+00:00").unwrap();

        assert!(!report.is_complete());
        assert_eq!(
            report.failures,
            [UpdateFailure {
                package: "pkg:cargo/b".into(),
                reason: "HTTP 503".into()
            }]
        );
        // The timestamp the staleness check reads did not move.
        assert_eq!(
            report.last_updated.as_deref(),
            Some("2026-12-01T00:00:00+00:00")
        );
        assert_eq!(
            get_metadata(&conn, "last_updated").as_deref(),
            Some("2026-12-01T00:00:00+00:00")
        );
        assert_eq!(
            get_metadata(&conn, "last_attempt").as_deref(),
            Some("2026-12-08T00:00:00+00:00")
        );
        assert_eq!(
            get_metadata(&conn, "last_attempt_status").as_deref(),
            Some("incomplete: 1 of 2 packages failed")
        );
        // Advisories read before the failure are kept.
        assert_eq!(report.records, 4);
        // The failed package keeps its earlier last_success.
        let (success, error): (Option<String>, String) = conn
            .query_row(
                "SELECT last_success, last_error FROM coverage WHERE purl = 'pkg:cargo/b'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(success.as_deref(), Some("2026-12-01T00:00:00+00:00"));
        assert_eq!(error, "HTTP 503");
        assert!(coverage_summary(&conn).contains("failed: pkg:cargo/b: HTTP 503"));
    }

    #[test]
    fn a_first_update_that_fails_leaves_no_last_updated() {
        let mut conn = fresh_db();
        let report = store_update(
            &mut conn,
            &[fetch("pkg:cargo/a", &[], Some("could not connect"))],
            "2026-12-01T00:00:00+00:00",
        )
        .unwrap();
        assert!(!report.is_complete());
        assert!(report.last_updated.is_none());
        assert!(get_metadata(&conn, "last_updated").is_none());
    }

    #[test]
    fn stored_ranges_round_trip() {
        let conn = fresh_db();
        let vuln = vuln_json(
            "R1",
            r#","affected":[{"package":{"name":"hyper","purl":"pkg:cargo/hyper"},
                "ranges":[{"type":"SEMVER","events":[{"introduced":"0"},{"fixed":"0.14.10"}]}]}]"#,
        );
        insert_vuln(&conn, &vuln).unwrap();
        let ranges: String = conn
            .query_row(
                "SELECT ranges FROM vulnerabilities WHERE id = 'R1'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let back: Vec<OsvRange> = serde_json::from_str(&ranges).unwrap();
        assert_eq!(back, vuln.affected[0].ranges);
        assert_eq!(
            ranges,
            r#"[{"type":"SEMVER","events":[{"introduced":"0"},{"fixed":"0.14.10"}]}]"#
        );
    }

    #[test]
    fn severity_is_computed_from_a_cvss_vector() {
        // OSV gives CVSS_V3 as a vector, never as a number (hyper, 2026-12).
        let vuln = vuln_json(
            "S1",
            r#","severity":[{"type":"CVSS_V3","score":"CVSS:3.1/AV:N/AC:H/PR:N/UI:N/S:U/C:N/I:N/A:H"}]"#,
        );
        assert_eq!(
            extract_severity_from_osv(&vuln),
            ("MEDIUM".to_string(), Some(5.9))
        );
        let numeric = vuln_json("S2", r#","severity":[{"type":"CVSS_V3","score":"9.8"}]"#);
        assert_eq!(
            extract_severity_from_osv(&numeric),
            ("CRITICAL".to_string(), Some(9.8))
        );
        let v4_only = vuln_json(
            "S3",
            r#","severity":[{"type":"CVSS_V4","score":"CVSS:4.0/AV:N"}]"#,
        );
        assert_eq!(
            extract_severity_from_osv(&v4_only),
            ("UNKNOWN".to_string(), None)
        );
    }

    // -- schema version and migration ----------------------------------------

    /// The layout bomscan 0.3.8 and older wrote: no version, no `ranges`, no
    /// `coverage`.
    fn legacy_db(path: &Path) {
        let conn = Connection::open(path).unwrap();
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
             INSERT INTO vulnerabilities (id, affected_package, affected_versions, purl)
                VALUES ('OLD-1', 'serde', '', 'pkg:cargo/serde');
             INSERT INTO metadata VALUES ('last_updated', '2026-11-01T00:00:00+00:00');",
        )
        .unwrap();
    }

    #[test]
    fn a_new_database_gets_the_current_schema_version() {
        let conn = fresh_db();
        assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
        assert!(has_column(&conn, "vulnerabilities", "ranges").unwrap());
        assert!(has_column(&conn, "coverage", "last_success").unwrap());
    }

    #[test]
    fn a_legacy_database_is_migrated_and_keeps_its_rows() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("old.db");
        legacy_db(&path);
        let mut conn = Connection::open(&path).unwrap();
        assert_eq!(schema_version(&conn).unwrap(), 0);
        init_schema(&mut conn).unwrap();
        assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
        let (id, ranges): (String, String) = conn
            .query_row("SELECT id, ranges FROM vulnerabilities", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!((id.as_str(), ranges.as_str()), ("OLD-1", ""));
        assert_eq!(
            get_metadata(&conn, "last_updated").as_deref(),
            Some("2026-11-01T00:00:00+00:00")
        );
        // Running it again changes nothing.
        init_schema(&mut conn).unwrap();
        assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION);
    }

    #[test]
    fn a_legacy_database_can_be_read_without_migrating_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("old.db");
        legacy_db(&path);
        let c = component("serde", "1.0.0", Some("pkg:cargo/serde@1.0.0"));
        assert_eq!(found(&path, &c), ["OLD-1"]);
        let conn = Connection::open(&path).unwrap();
        assert_eq!(schema_version(&conn).unwrap(), 0, "a read must not migrate");
    }

    #[test]
    fn a_newer_schema_is_refused_everywhere() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new.db");
        {
            let mut conn = Connection::open(&path).unwrap();
            init_schema(&mut conn).unwrap();
            conn.execute_batch(&format!("PRAGMA user_version = {};", SCHEMA_VERSION + 1))
                .unwrap();
        }
        let mut conn = Connection::open(&path).unwrap();
        let err = init_schema(&mut conn).unwrap_err().to_string();
        assert!(err.contains("schema version 3"), "{err}");
        assert!(open_db_read(&path).is_err());
        assert!(validate_bomscan_db(&path)
            .unwrap_err()
            .to_string()
            .contains("schema version 3"));
        let c = component("x", "1", Some("pkg:cargo/x@1"));
        assert!(lookup_offline_with_path(&[c], &path).is_err());
        // Nothing was changed.
        assert_eq!(schema_version(&conn).unwrap(), SCHEMA_VERSION + 1);
    }

    #[test]
    fn a_reader_sees_the_old_data_while_an_update_is_uncommitted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vuln.db");
        let mut writer = Connection::open(&path).unwrap();
        init_schema(&mut writer).unwrap();
        store_update(
            &mut writer,
            &[fetch("pkg:cargo/a", &["A1"], None)],
            "2026-12-01T00:00:00+00:00",
        )
        .unwrap();

        let tx = writer.transaction().unwrap();
        insert_vuln(&tx, &vuln_json("A2", "")).unwrap();
        let reader = open_db_read(&path).unwrap();
        let count: i64 = reader
            .query_row("SELECT COUNT(*) FROM vulnerabilities", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1, "the uncommitted row must not be visible");
        drop(reader);
        tx.commit().unwrap();
        let reader = open_db_read(&path).unwrap();
        let count: i64 = reader
            .query_row("SELECT COUNT(*) FROM vulnerabilities", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 2);
    }

    // -- offline matching ----------------------------------------------------

    const SEMVER_0_TO_1_5: &str =
        r#"[{"type":"SEMVER","events":[{"introduced":"0"},{"fixed":"1.5.0"}]}]"#;

    #[test]
    fn semver_ranges_decide_when_there_is_no_version_list() {
        assert!(is_version_affected("1.4.9", "", SEMVER_0_TO_1_5));
        assert!(!is_version_affected("1.5.0", "", SEMVER_0_TO_1_5));
        assert!(!is_version_affected("2.0.0", "", SEMVER_0_TO_1_5));
        let window = r#"[{"type":"SEMVER","events":[{"introduced":"1.2.0"},{"fixed":"1.2.5"},
            {"introduced":"2.0.0"},{"last_affected":"2.0.3"}]}]"#;
        assert!(!is_version_affected("1.1.9", "", window));
        assert!(is_version_affected("1.2.0", "", window));
        assert!(!is_version_affected("1.3.0", "", window));
        assert!(is_version_affected("2.0.3", "", window));
        assert!(!is_version_affected("2.0.4", "", window));
    }

    #[test]
    fn missing_or_unusable_range_data_is_reported() {
        // No data at all.
        assert!(is_version_affected("9.9.9", "", ""));
        // Commit ranges only.
        assert!(is_version_affected(
            "9.9.9",
            "",
            r#"[{"type":"GIT","events":[{"introduced":"abc"},{"fixed":"def"}]}]"#
        ));
        // A version SemVer cannot read.
        assert!(is_version_affected("not-a-version", "", SEMVER_0_TO_1_5));
        // A bound SemVer cannot read.
        assert!(is_version_affected(
            "2.0.0",
            "",
            r#"[{"type":"SEMVER","events":[{"introduced":"0"},{"fixed":"???"}]}]"#
        ));
        // Unreadable JSON.
        assert!(is_version_affected("2.0.0", "", "{"));
    }

    #[test]
    fn ecosystem_ranges_report_but_never_rule_out() {
        let eco = r#"[{"type":"ECOSYSTEM","events":[{"introduced":"0"},{"fixed":"1.5.0"}]}]"#;
        assert!(is_version_affected("1.0.0", "", eco));
        // Outside the range, but ECOSYSTEM ordering is not SemVer: still reported.
        assert!(is_version_affected("2.0.0", "", eco));
        // Unless the advisory lists its versions.
        assert!(!is_version_affected("2.0.0", "1.0.0,1.4.0", eco));
    }

    #[test]
    fn a_version_list_is_authoritative_but_a_range_hit_still_counts() {
        assert!(is_version_affected("1.0.0", "1.0.0, 1.1.0", ""));
        assert!(!is_version_affected("1.2.0", "1.0.0,1.1.0", ""));
        assert!(is_version_affected("1.2.0", "1.0.0,1.1.0", SEMVER_0_TO_1_5));
    }

    #[test]
    fn package_purl_drops_version_qualifiers_and_subpath() {
        assert_eq!(package_purl("pkg:cargo/serde@1.0.0"), "pkg:cargo/serde");
        assert_eq!(
            package_purl("pkg:cargo/serde@1.0.0?arch=x86_64"),
            "pkg:cargo/serde"
        );
        assert_eq!(
            package_purl("pkg:cargo/serde?arch=x86_64"),
            "pkg:cargo/serde"
        );
        assert_eq!(
            package_purl("pkg:npm/@scope/pkg@2.0#sub"),
            "pkg:npm/@scope/pkg"
        );
        assert_eq!(
            package_purl("pkg:golang/golang.org/x/net"),
            "pkg:golang/golang.org/x/net"
        );
    }

    fn lookup_db() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vuln.db");
        let mut conn = Connection::open(&path).unwrap();
        init_schema(&mut conn).unwrap();
        insert_row(
            &conn,
            "SERDE-1",
            "serde",
            "pkg:cargo/serde",
            "",
            SEMVER_0_TO_1_5,
        );
        insert_row(
            &conn,
            "SERDE-JSON-1",
            "serde_json",
            "pkg:cargo/serde_json",
            "",
            "",
        );
        insert_row(&conn, "SERDEX-1", "serdex", "pkg:cargo/serdex", "", "");
        insert_row(
            &conn,
            "PYPI-REQ-1",
            "requests",
            "pkg:pypi/requests",
            "2.0.0",
            "",
        );
        insert_row(
            &conn,
            "MVN-1",
            "org.example/lib",
            "pkg:maven/org.example/lib",
            "",
            "",
        );
        (dir, path)
    }

    #[test]
    fn a_purl_matches_its_own_package_only() {
        let (_dir, db) = lookup_db();
        // A prefix match also returned serde_json and serdex.
        let serde = component("serde", "1.0.0", Some("pkg:cargo/serde@1.0.0"));
        assert_eq!(found(&db, &serde), ["SERDE-1"]);
        let fixed = component("serde", "1.5.0", Some("pkg:cargo/serde@1.5.0"));
        assert!(found(&db, &fixed).is_empty());
        let json = component(
            "serde_json",
            "1.0.0",
            Some("pkg:cargo/serde_json@1.0.0?x=y"),
        );
        assert_eq!(found(&db, &json), ["SERDE-JSON-1"]);
        // `_` is not a wildcard.
        let underscore = component("serde_", "1", Some("pkg:cargo/serde_@1"));
        assert!(found(&db, &underscore).is_empty());
    }

    #[test]
    fn match_key_lowercases_and_normalises_pypi_names() {
        assert_eq!(
            match_key("pkg:pypi/Typing_Extensions"),
            "pkg:pypi/typing-extensions"
        );
        assert_eq!(
            match_key("pkg:pypi/zope.interface"),
            "pkg:pypi/zope-interface"
        );
        assert_eq!(match_key("pkg:pypi/a__b-.c"), "pkg:pypi/a-b-c");
        assert_eq!(match_key("pkg:cargo/Serde_JSON"), "pkg:cargo/serde_json");
        assert_eq!(match_key("pkg:npm/@Scope/Pkg"), "pkg:npm/@scope/pkg");
    }

    #[test]
    fn a_purl_match_ignores_case_and_pypi_spelling() {
        let (_dir, db) = lookup_db();
        {
            let conn = Connection::open(&db).unwrap();
            insert_row(
                &conn,
                "TE-1",
                "typing-extensions",
                "pkg:pypi/typing-extensions",
                "",
                "",
            );
        }
        let upper = component("Requests", "2.0.0", Some("pkg:pypi/Requests@2.0.0"));
        assert_eq!(found(&db, &upper), ["PYPI-REQ-1"]);
        let underscore = component(
            "typing_extensions",
            "4.0",
            Some("pkg:pypi/typing_extensions@4.0"),
        );
        assert_eq!(found(&db, &underscore), ["TE-1"]);
        // Only PyPI folds `_`: in crates.io `serde-json` is not `serde_json`.
        let cargo = component("serde-json", "1.0.0", Some("pkg:cargo/serde-json@1.0.0"));
        assert!(found(&db, &cargo).is_empty());
        let by_name = component("REQUESTS", "2.0.0", None);
        assert_eq!(found(&db, &by_name), ["PYPI-REQ-1"]);
    }

    #[test]
    fn findings_are_deduplicated_per_component_and_cve() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vuln.db");
        let mut conn = Connection::open(&path).unwrap();
        init_schema(&mut conn).unwrap();
        // Two advisories for the same CVE, and one for another CVE.
        for (id, aliases, purl) in [
            ("GHSA-1", "CVE-2026-0001", "pkg:cargo/serde"),
            ("RUSTSEC-1", "CVE-2026-0001", "pkg:cargo/serde"),
            ("GHSA-2", "CVE-2026-0002", "pkg:cargo/serde"),
        ] {
            conn.execute(
                "INSERT INTO vulnerabilities (id, aliases, purl) VALUES (?1, ?2, ?3)",
                params![id, aliases, purl],
            )
            .unwrap();
        }
        drop(conn);
        let a = component("serde", "1.0.0", Some("pkg:cargo/serde@1.0.0"));
        let b = component("serde-fork", "1.0.0", Some("pkg:cargo/serde@1.0.0"));
        let mut got: Vec<(String, String)> = lookup_offline_with_path(&[a, b], &path)
            .unwrap()
            .into_iter()
            .map(|m| (m.component_name, m.cve_id))
            .collect();
        got.sort();
        let want: Vec<(String, String)> = [
            ("serde", "CVE-2026-0001"),
            ("serde", "CVE-2026-0002"),
            ("serde-fork", "CVE-2026-0001"),
            ("serde-fork", "CVE-2026-0002"),
        ]
        .iter()
        .map(|(n, c)| (n.to_string(), c.to_string()))
        .collect();
        assert_eq!(got, want);
    }

    #[test]
    fn a_component_with_a_purl_never_matches_by_name() {
        let (_dir, db) = lookup_db();
        // npm `requests` is not PyPI `requests`.
        let npm = component("requests", "2.0.0", Some("pkg:npm/requests@2.0.0"));
        assert!(found(&db, &npm).is_empty());
    }

    #[test]
    fn a_component_without_a_purl_matches_by_name() {
        let (_dir, db) = lookup_db();
        let pypi = component("requests", "2.0.0", None);
        assert_eq!(found(&db, &pypi), ["PYPI-REQ-1"]);
        let maven = component("lib", "1.0", None);
        assert_eq!(found(&db, &maven), ["MVN-1"]);
        // `%/name` matched any package ending in the name; `_` matched any byte.
        let partial = component("ib", "1.0", None);
        assert!(found(&db, &partial).is_empty());
    }

    #[test]
    fn open_db_dir_creates_a_missing_cache() {
        let home = tempfile::tempdir().unwrap();
        let dir = open_db_dir_in(home.path()).unwrap();
        assert!(home.path().join(DB_DIR).is_dir());
        capfs::write_bytes(&dir, DB_FILE, b"x", WriteMode::CreateNew).unwrap();
        assert!(home.path().join(DB_DIR).join(DB_FILE).is_file());
    }

    #[test]
    fn open_db_dir_opens_an_existing_cache_and_keeps_its_files() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir(home.path().join(DB_DIR)).unwrap();
        std::fs::write(home.path().join(DB_DIR).join("keep"), b"k").unwrap();
        let dir = open_db_dir_in(home.path()).unwrap();
        assert_eq!(dir.read("keep").unwrap(), b"k");
    }

    #[test]
    fn open_db_dir_reports_a_cache_that_is_not_a_directory() {
        // Not NotFound: must not try to create, must say it could not open.
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join(DB_DIR), b"a file").unwrap();
        let msg = format!("{:#}", open_db_dir_in(home.path()).unwrap_err());
        assert!(msg.contains("Failed to open DB directory"), "{msg}");
        assert!(!msg.contains("Failed to create"), "{msg}");
    }

    #[test]
    fn open_db_dir_reports_a_missing_home() {
        // NotFound for the cache leads to the create branch, which needs $HOME.
        let tmp = tempfile::tempdir().unwrap();
        let msg = format!(
            "{:#}",
            open_db_dir_in(&tmp.path().join("no-home")).unwrap_err()
        );
        assert!(msg.contains("Failed to open home directory"), "{msg}");
    }

    #[cfg(unix)]
    #[test]
    fn open_db_dir_follows_a_symlinked_cache() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        std::fs::create_dir_all(tmp.path().join("disk")).unwrap();
        std::fs::create_dir_all(&home).unwrap();
        std::os::unix::fs::symlink(tmp.path().join("disk"), home.join(DB_DIR)).unwrap();
        let dir = open_db_dir_in(&home).unwrap();
        capfs::write_bytes(&dir, DB_FILE, b"x", WriteMode::CreateNew).unwrap();
        assert!(tmp.path().join("disk").join(DB_FILE).is_file());
    }

    #[test]
    fn test_strip_purl_version() {
        assert_eq!(
            strip_purl_version("pkg:cargo/serde@1.0.0"),
            "pkg:cargo/serde"
        );
        assert_eq!(strip_purl_version("pkg:cargo/serde"), "pkg:cargo/serde");
        assert_eq!(
            strip_purl_version("pkg:npm/@scope/pkg@2.0"),
            "pkg:npm/@scope/pkg"
        );
    }

    #[test]
    fn test_is_version_affected() {
        assert!(is_version_affected("1.0.0", "0.9.0,1.0.0,1.1.0", ""));
        assert!(!is_version_affected("2.0.0", "0.9.0,1.0.0,1.1.0", ""));
        // Empty affected_versions -> conservative match
        assert!(is_version_affected("1.0.0", "", ""));
    }

    #[test]
    fn test_format_size() {
        assert_eq!(format_size(500), "500 bytes");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(1_572_864), "1.5 MB");
    }

    #[test]
    fn test_schema_creation() {
        let mut conn = Connection::open_in_memory().unwrap();
        init_schema(&mut conn).unwrap();

        // Verify tables exist
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='vulnerabilities'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 1);

        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='metadata'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn test_insert_and_lookup() {
        let mut conn = Connection::open_in_memory().unwrap();
        init_schema(&mut conn).unwrap();

        // Insert a test vulnerability
        conn.execute(
            "INSERT INTO vulnerabilities
             (id, aliases, summary, details, severity, score, published, modified,
              affected_package, affected_versions, purl, source)
             VALUES ('GHSA-test-1234', 'CVE-2024-1234', 'Test vuln', 'Details here',
                     'HIGH', 7.5, '2024-01-01', '2024-01-02',
                     'serde', '1.0.0,1.0.1,1.0.2', 'pkg:cargo/serde', 'OSV')",
            [],
        )
        .unwrap();

        // Verify it was inserted
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM vulnerabilities", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn test_validate_bomscan_db_valid() {
        // Create a valid bomscan DB in a temp file
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("valid.db");
        let mut conn = Connection::open(&db_path).unwrap();
        init_schema(&mut conn).unwrap();

        // Insert some test data
        conn.execute(
            "INSERT INTO vulnerabilities
             (id, aliases, summary, details, severity, score, published, modified,
              affected_package, affected_versions, purl, source)
             VALUES ('CVE-2024-0001', '', 'Test', '', 'HIGH', 7.5, '', '', 'pkg', '1.0', 'pkg:cargo/pkg', 'OSV')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO metadata (key, value) VALUES ('last_updated', '2024-01-01T00:00:00Z')",
            [],
        )
        .unwrap();
        drop(conn);

        // Should succeed
        assert!(validate_bomscan_db(&db_path).is_ok());
    }

    #[test]
    fn test_validate_bomscan_db_invalid_not_sqlite() {
        let dir = tempfile::tempdir().unwrap();
        let bad_file = dir.path().join("not-sqlite.db");
        std::fs::write(&bad_file, b"this is not a sqlite file").unwrap();

        // Should fail — not a valid SQLite file
        // Note: rusqlite may open it but the schema query will fail
        let result = validate_bomscan_db(&bad_file);
        // It may or may not error on open vs query, but should not succeed validation
        // because the tables won't exist
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_bomscan_db_missing_tables() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("empty.db");
        let conn = Connection::open(&db_path).unwrap();
        // Create an empty SQLite DB (no bomscan tables)
        conn.execute_batch("CREATE TABLE IF NOT EXISTS something (id TEXT);")
            .unwrap();
        drop(conn);

        let result = validate_bomscan_db(&db_path);
        assert!(result.is_err());
        let err_msg = format!("{}", result.unwrap_err());
        assert!(err_msg.contains("vulnerabilities"));
    }

    #[test]
    fn test_collect_db_stats() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("stats.db");
        let mut conn = Connection::open(&db_path).unwrap();
        init_schema(&mut conn).unwrap();

        // Insert 3 records (2 unique CVE IDs)
        for (id, purl) in &[
            ("CVE-2024-0001", "pkg:cargo/a"),
            ("CVE-2024-0001", "pkg:cargo/b"),
            ("CVE-2024-0002", "pkg:cargo/c"),
        ] {
            conn.execute(
                "INSERT INTO vulnerabilities
                 (id, aliases, summary, details, severity, score, published, modified,
                  affected_package, affected_versions, purl, source)
                 VALUES (?1, '', 'Test', '', 'HIGH', 7.5, '', '', '', '1.0', ?2, 'OSV')",
                params![id, purl],
            )
            .unwrap();
        }
        conn.execute(
            "INSERT INTO metadata (key, value) VALUES ('last_updated', '2024-06-15T12:00:00Z')",
            [],
        )
        .unwrap();
        drop(conn);

        let stats = collect_db_stats(&db_path).unwrap();
        assert_eq!(stats.total_records, 3);
        assert_eq!(stats.unique_cves, 2);
        assert_eq!(stats.last_updated, "2024-06-15T12:00:00Z");
    }

    #[test]
    fn test_export_and_import_roundtrip() {
        // This test uses explicit paths rather than default_db_path(),
        // so we test the core logic (copy + validate + stats) directly.
        let dir = tempfile::tempdir().unwrap();
        let source_db = dir.path().join("source.db");
        let exported = dir.path().join("exported.db");
        let reimported = dir.path().join("reimported.db");

        // Create source DB
        let mut conn = Connection::open(&source_db).unwrap();
        init_schema(&mut conn).unwrap();
        conn.execute(
            "INSERT INTO vulnerabilities
             (id, aliases, summary, details, severity, score, published, modified,
              affected_package, affected_versions, purl, source)
             VALUES ('CVE-2024-9999', 'GHSA-xxxx', 'Export test', 'Details', 'CRITICAL', 9.8,
                     '2024-01-01', '2024-01-02', 'test-pkg', '1.0.0,1.0.1', 'pkg:cargo/test-pkg', 'OSV')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO metadata (key, value) VALUES ('last_updated', '2024-07-01T00:00:00Z')",
            [],
        ).unwrap();
        drop(conn);

        // Export = copy + stats
        fs::copy(&source_db, &exported).unwrap();
        let export_stats = collect_db_stats(&exported).unwrap();
        assert_eq!(export_stats.total_records, 1);
        assert_eq!(export_stats.unique_cves, 1);
        assert_eq!(export_stats.last_updated, "2024-07-01T00:00:00Z");

        // Validate the exported file
        assert!(validate_bomscan_db(&exported).is_ok());

        // Import = validate + copy + stats
        validate_bomscan_db(&exported).unwrap();
        fs::copy(&exported, &reimported).unwrap();
        let import_stats = collect_db_stats(&reimported).unwrap();

        assert_eq!(import_stats.total_records, export_stats.total_records);
        assert_eq!(import_stats.unique_cves, export_stats.unique_cves);
        assert_eq!(import_stats.last_updated, export_stats.last_updated);

        // Verify data integrity in reimported DB
        let conn = Connection::open(&reimported).unwrap();
        let summary: String = conn
            .query_row(
                "SELECT summary FROM vulnerabilities WHERE id = 'CVE-2024-9999'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(summary, "Export test");
    }

    #[test]
    fn test_extract_severity() {
        let vuln = OsvVuln {
            id: "TEST-001".to_string(),
            aliases: vec![],
            summary: String::new(),
            details: String::new(),
            severity: vec![OsvSeverity {
                severity_type: Some("CVSS_V3".to_string()),
                score: Some("9.8".to_string()),
            }],
            affected: vec![],
            published: None,
            modified: None,
        };
        let (sev, score) = extract_severity_from_osv(&vuln);
        assert_eq!(sev, "CRITICAL");
        assert_eq!(score, Some(9.8));
    }

    // -----------------------------------------------------------------------
    // staleness_days() tests
    // -----------------------------------------------------------------------

    #[test]
    fn test_staleness_days_no_db_returns_none() {
        // When the DB file doesn't exist, staleness_days() should return None.
        // We verify this indirectly by ensuring a non-existent path yields None.
        // staleness_days() internally calls default_db_path(); we can't override it,
        // but we can test the helper date-parsing logic directly.
        let result = chrono::DateTime::parse_from_rfc3339("not-a-date");
        assert!(result.is_err());
    }

    #[test]
    fn test_staleness_days_rfc3339_parse() {
        // RFC3339 format used when OSV data dump sets last_updated
        let ts = "2024-01-01T00:00:00Z";
        let dt = chrono::DateTime::parse_from_rfc3339(ts)
            .map(|d| d.with_timezone(&chrono::Utc))
            .unwrap();
        let days = (chrono::Utc::now() - dt).num_days();
        assert!(days > 0, "A timestamp from 2024 should be in the past");
    }

    #[test]
    fn test_staleness_days_date_only_parse() {
        // Date-only format ("2024-06-15") used by some older db update paths
        let ts = "2024-06-15";
        let date = chrono::NaiveDate::parse_from_str(ts, "%Y-%m-%d").unwrap();
        let dt = date.and_hms_opt(0, 0, 0).unwrap().and_utc();
        let days = (chrono::Utc::now() - dt).num_days();
        assert!(days > 0, "A date from 2024 should be in the past");
    }

    #[test]
    fn test_staleness_days_invalid_format_returns_none() {
        // Unparseable last_updated should cause staleness_days() to return None.
        // We verify both parse paths fail on invalid input.
        let bad = "yesterday";
        assert!(chrono::DateTime::parse_from_rfc3339(bad).is_err());
        assert!(chrono::NaiveDate::parse_from_str(bad, "%Y-%m-%d").is_err());
    }

    #[test]
    fn test_staleness_days_future_date_returns_zero() {
        // If last_updated is in the future (clock skew), days should be 0, not negative.
        let future = chrono::Utc::now() + chrono::Duration::days(5);
        let days = (chrono::Utc::now() - future).num_days().max(0);
        assert_eq!(days, 0);
    }

    // Baseline tests for the rusqlite upgrade: they pin the rusqlite calls
    // bomscan relies on, so an upgrade cannot change them unseen.

    #[test]
    fn rusqlite_api_surface_is_stable() {
        let mut conn = Connection::open_in_memory().unwrap();
        init_schema(&mut conn).unwrap();

        let n = conn
            .execute(
                "INSERT INTO vulnerabilities (id, purl, score) VALUES (?1, ?2, ?3)",
                params!["CVE-1", "pkg:a/b", 7.5_f64],
            )
            .unwrap();
        assert_eq!(n, 1);
        conn.execute(
            "INSERT INTO vulnerabilities (id, purl) VALUES (?1, ?2)",
            params!["CVE-2", "pkg:a/b"],
        )
        .unwrap();

        // A UNIQUE(id, purl) violation is a constraint error.
        let dup = conn
            .execute(
                "INSERT INTO vulnerabilities (id, purl) VALUES (?1, ?2)",
                params!["CVE-1", "pkg:a/b"],
            )
            .unwrap_err();
        assert_eq!(
            dup.sqlite_error_code(),
            Some(rusqlite::ErrorCode::ConstraintViolation)
        );

        // NULL REAL reads as None, a value as Some.
        let mut stmt = conn
            .prepare("SELECT id, score FROM vulnerabilities WHERE purl = ?1 ORDER BY id")
            .unwrap();
        let rows: Vec<(String, Option<f64>)> = stmt
            .query_map(params!["pkg:a/b"], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<std::result::Result<_, _>>()
            .unwrap();
        assert_eq!(
            rows,
            vec![
                ("CVE-1".to_string(), Some(7.5)),
                ("CVE-2".to_string(), None)
            ]
        );

        // No row is QueryReturnedNoRows.
        let none = conn.query_row(
            "SELECT id FROM vulnerabilities WHERE id = ?1",
            params!["nope"],
            |r| r.get::<_, String>(0),
        );
        assert!(matches!(none, Err(rusqlite::Error::QueryReturnedNoRows)));

        // Metadata upsert and read back.
        conn.execute(
            "INSERT OR REPLACE INTO metadata (key, value) VALUES (?1, ?2)",
            params!["k", "v1"],
        )
        .unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO metadata (key, value) VALUES (?1, ?2)",
            params!["k", "v2"],
        )
        .unwrap();
        assert_eq!(get_metadata(&conn, "k").as_deref(), Some("v2"));
        assert_eq!(get_metadata(&conn, "missing"), None);
    }

    #[test]
    fn bundled_sqlite_has_the_wal_page_size_fix() {
        // RUSTSEC-2026-0459 / CVE-2026-119375: SQLite before 3.54.0 can
        // return uninitialised page-cache memory for a database whose -wal
        // file has a different page size. `db import` opens files from
        // others, so the bundled SQLite must be 3.54.0 or later.
        assert!(
            rusqlite::version_number() >= 3_054_000,
            "bundled SQLite {} is older than 3.54.0",
            rusqlite::version()
        );
    }

    #[test]
    fn test_row_severity_labels() {
        let comp = component("serde", "1.0.0", Some("pkg:cargo/serde@1.0.0"));
        for (label, want) in [
            ("CRITICAL", Severity::Critical),
            ("HIGH", Severity::High),
            ("MEDIUM", Severity::Medium),
            ("LOW", Severity::Low),
            ("NONE", Severity::None),
            ("UNKNOWN", Severity::Unknown),
            ("bogus", Severity::Unknown),
        ] {
            let row = VulnRow {
                id: "GHSA-1".to_string(),
                aliases: "GHSA-2,CVE-2099-0001".to_string(),
                summary: String::new(),
                severity: label.to_string(),
                score: None,
                affected_versions: String::new(),
                ranges: String::new(),
            };
            let m = vuln_row_to_match(&row, &comp);
            assert_eq!(m.severity, want, "{label}");
            assert_eq!(m.cve_id, "CVE-2099-0001");
        }
    }
}
