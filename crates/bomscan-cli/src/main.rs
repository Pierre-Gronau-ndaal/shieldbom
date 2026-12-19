mod init;

use anyhow::Result;
use clap::{CommandFactory, Parser};
use tracing_subscriber::EnvFilter;

use bomscan_cli::cli::{self, Cli, Commands, UpdateAction};
use bomscan_cli::updater;

/// mimalloc in secure mode: guard pages, encrypted free lists and randomized
/// allocation make heap corruption in a C dependency harder to exploit.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();

    // --check-update and --self-update are terminal: act, print, exit.
    if let Some(action) = cli.update_action() {
        std::process::exit(run_update(action, cli.no_self_update));
    }

    let Some(command) = cli.command else {
        // No subcommand and no update action: show usage, exit 2 as clap does.
        let _ = Cli::command().print_help();
        std::process::exit(2);
    };

    match command {
        Commands::Scan(args) => commands::scan(args).await,
        Commands::Validate(args) => commands::validate(args),
        Commands::Db(args) => commands::db(args).await,
        Commands::Init(args) => commands::init(&args),
        Commands::Version => {
            println!("bomscan {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
    }
}

/// Run `--check-update` or `--self-update` and return the exit code.
fn run_update(action: UpdateAction, no_self_update_flag: bool) -> i32 {
    match action {
        UpdateAction::Check => {
            let outcome = updater::check();
            println!("{outcome}");
            outcome.exit_code()
        }
        UpdateAction::Install => {
            let env = std::env::var(updater::NO_SELF_UPDATE_ENV).ok();
            let disabled = updater::self_update_disabled(no_self_update_flag, env.as_deref());
            match updater::perform(disabled) {
                Ok(outcome @ updater::UpdateOutcome::DisabledByPolicy) => {
                    eprintln!("{outcome}");
                    outcome.exit_code()
                }
                Ok(outcome) => {
                    println!("{outcome}");
                    outcome.exit_code()
                }
                Err(e) => {
                    eprintln!(
                        "bomscan {} ({}): self-update failed: {e}; the installed binary was not changed",
                        env!("CARGO_PKG_VERSION"),
                        self_update::get_target()
                    );
                    updater::EXIT_UPDATE_FAILED
                }
            }
        }
    }
}

mod commands {
    use crate::cli::{DbArgs, DbCommands, InitArgs, ScanArgs, ValidateArgs}; // DbExportArgs, DbImportArgs used via DbCommands
    use anyhow::{bail, Context, Result};
    use bomscan_core::db;
    use bomscan_core::license;
    use bomscan_core::models::AnalysisReport;
    use bomscan_core::parser;
    use bomscan_core::report;
    use bomscan_core::report::OutputFormat;
    use bomscan_core::vuln;

    pub async fn scan(args: Box<ScanArgs>) -> Result<()> {
        // Validate --sync requirements upfront
        if args.sync && args.api_key.is_none() {
            bail!(
                "--sync requires an API key. Set --api-key or BOMSCAN_API_KEY environment variable.\n\
                 Register at your bomscan server: POST /api/v1/auth/register"
            );
        }

        // The database an offline scan reads: --db, or ~/.bomscan/vuln.db.
        let offline_db = if args.offline {
            Some(match &args.db {
                Some(path) => path.clone(),
                None => db::default_db_path()?,
            })
        } else {
            None
        };

        // DB staleness check (offline mode only; online mode uses live APIs)
        if let Some(db_path) = &offline_db {
            match db::staleness_days_of(db_path) {
                Some(days) if days >= 30 && !args.allow_stale => {
                    eprintln!(
                        "Error: Vulnerability database is {days} days old (last updated >30 days ago).\n\
                         Run 'bomscan db update' to refresh, or pass --allow-stale to override."
                    );
                    std::process::exit(2);
                }
                Some(days) if days >= 7 => {
                    eprintln!(
                        "Warning: Vulnerability database is {days} days old. \
                         Run 'bomscan db update' to refresh."
                    );
                }
                _ => {}
            }
        }

        let sbom = match parser::parse_sbom(&args.file) {
            Ok(sbom) => sbom,
            Err(e) => {
                eprintln!("Error: {e:#}");
                std::process::exit(2);
            }
        };
        eprintln!(
            "Parsed {} components from {:?} ({})",
            sbom.components.len(),
            args.file,
            sbom.format_detected
        );

        if sbom.components.is_empty() {
            eprintln!(
                "Warning: No components found in SBOM file. The file may be malformed or empty."
            );
            std::process::exit(2);
        }

        let (vulns, scan_gaps, unverified) = if let Some(db_path) = &offline_db {
            (
                vuln::match_offline_with_path(&sbom.components, db_path).await?,
                Vec::new(),
                Vec::new(),
            )
        } else {
            let outcome = vuln::match_vulnerabilities(&sbom.components, args.nvd).await?;
            (outcome.vulns, outcome.gaps, outcome.unverified)
        };
        eprintln!("Found {} vulnerabilities", vulns.len());
        warn_scan_gaps(&scan_gaps);
        if !unverified.is_empty() {
            eprintln!(
                "Note: {} Debian/Ubuntu component(s) have no source package information \
                 (no usable `upstream` qualifier) and no findings. OSV.dev indexes these by source \
                 package, so vulnerabilities may have been missed: {}",
                unverified.len(),
                bomscan_core::report::summarize_names(&unverified)
            );
        }
        if args.offline {
            eprintln!(
                "Note: offline scan. Only the local database snapshot was consulted and the \
                 CISA KEV catalogue was not checked. Components the snapshot has no data for \
                 are not flagged, so a clean result is not a complete scan."
            );
        }

        let license_issues = license::check(&sbom.components);
        eprintln!("Found {} license issues", license_issues.len());

        let analysis = AnalysisReport::new(
            args.file.clone(),
            sbom.format_detected,
            sbom.components,
            vulns,
            license_issues,
        )
        .with_scan_gaps(scan_gaps)
        .with_offline(args.offline)
        .with_unverified(unverified);

        let severity = args.severity_threshold();
        let product = args.product_metadata();
        let format = args.format.unwrap_or(OutputFormat::Table);

        // An unidentified CRA report cannot serve as technical documentation.
        // Say so loudly rather than emitting placeholders that look official.
        if matches!(format, OutputFormat::Cra) {
            let missing = product.missing_identification();
            if !missing.is_empty() {
                eprintln!(
                    "Warning: incomplete product identification ({} missing). The CRA report \
                     will contain placeholders and is marked as not suitable for compliance use.",
                    missing.join(", ")
                );
            }
        }

        report::render_with_product(&analysis, format, &product)?;

        // Write SVG badge if requested
        if let Some(badge_path) = &args.badge {
            bomscan_core::report::write_badge(&analysis, badge_path)?;
            let ts = bomscan_core::report::badge::current_utc_timestamp();
            eprintln!("Badge written to {}", badge_path.display());
            eprintln!("README snippet:");
            eprintln!(
                "  ![bomscan](./{name})  <!-- last scanned: {ts} -->",
                name = badge_path.file_name().unwrap_or_default().to_string_lossy(),
            );
        }

        // Upload to server if --sync is enabled
        if args.sync {
            let api_key = args.api_key.as_deref().unwrap();
            sync_to_server(&analysis, api_key, &args.server).await?;
        }

        let exit_code = analysis.exit_code(&severity);
        if exit_code != 0 {
            std::process::exit(exit_code);
        }

        Ok(())
    }

    /// Failed lookups go to stderr unconditionally: a quiet "0 vulnerabilities"
    /// after a failed query is the worst output this tool can produce.
    fn warn_scan_gaps(gaps: &[bomscan_core::models::ScanGap]) {
        const SHOWN: usize = 10;
        if gaps.is_empty() {
            return;
        }
        eprintln!(
            "Warning: SCAN INCOMPLETE - {} vulnerability lookup(s) failed or were not possible. \
             The result is NOT evidence of absence of vulnerabilities (exit code 2).",
            gaps.len()
        );
        for gap in gaps.iter().take(SHOWN) {
            eprintln!("  - {}", bomscan_core::report::format_scan_gap(gap));
        }
        if gaps.len() > SHOWN {
            eprintln!("  ... and {} more", gaps.len() - SHOWN);
        }
    }

    async fn sync_to_server(
        report: &AnalysisReport,
        api_key: &str,
        server_url: &str,
    ) -> Result<()> {
        eprintln!("Syncing scan results to {}...", server_url);

        let client = bomscan_core::http::client_builder()?.build()?;
        let url = format!("{}/api/v1/scans", server_url.trim_end_matches('/'));

        let response = client
            .post(&url)
            .header("Authorization", format!("Bearer {}", api_key))
            .json(report)
            .send()
            .await
            .context("Failed to connect to bomscan server")?;

        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            bail!("Authentication failed: invalid API key");
        }

        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            bail!("Server returned {}: {}", status, body);
        }

        let scan: SyncResponse = response
            .json()
            .await
            .context("Failed to parse server response")?;

        eprintln!(
            "Scan uploaded successfully (id: {}, components: {}, vulns: {})",
            scan.id, scan.total_components, scan.total_vulns
        );

        Ok(())
    }

    #[derive(serde::Deserialize)]
    struct SyncResponse {
        id: String,
        total_components: i64,
        total_vulns: i64,
    }

    pub fn init(args: &InitArgs) -> Result<()> {
        crate::init::run(args)
    }

    pub fn validate(args: ValidateArgs) -> Result<()> {
        match parser::parse_sbom(&args.file) {
            Ok(sbom) => {
                println!(
                    "Valid {} with {} components",
                    sbom.format_detected,
                    sbom.components.len()
                );
                Ok(())
            }
            Err(e) => {
                eprintln!("Validation failed: {e}");
                std::process::exit(2);
            }
        }
    }

    pub async fn db(args: DbArgs) -> Result<()> {
        match args.command {
            DbCommands::Update => {
                eprintln!("Updating vulnerability database...");
                let report = bomscan_core::db::update().await?;
                eprintln!(
                    "\n{} advisories fetched for {} seed packages, {} records in the database.",
                    report.fetched, report.packages, report.records
                );
                if report.is_complete() {
                    eprintln!("Database updated successfully.");
                    return Ok(());
                }
                // An incomplete update must not look like a refresh: the
                // timestamp stays, and the exit code says so (as for a scan).
                eprintln!(
                    "Warning: UPDATE INCOMPLETE - {} of {} seed packages could not be fetched \
                     completely (exit code 2). Data that was read is kept; 'last updated' is \
                     unchanged ({}).",
                    report.failures.len(),
                    report.packages,
                    report.last_updated.as_deref().unwrap_or("never")
                );
                for failure in &report.failures {
                    eprintln!("  - {}: {}", failure.package, failure.reason);
                }
                std::process::exit(2);
            }
            DbCommands::Info => {
                let info = bomscan_core::db::info()?;
                println!("{info}");
                Ok(())
            }
            DbCommands::Export(args) => {
                let stats = bomscan_core::db::export(&args.output)?;
                eprintln!("Database exported successfully.");
                eprintln!("  Output:       {}", args.output.display());
                eprintln!("  CVE records:  {}", stats.total_records);
                eprintln!("  Unique CVEs:  {}", stats.unique_cves);
                eprintln!("  Last updated: {}", stats.last_updated);
                eprintln!("  File size:    {}", stats.file_size);
                Ok(())
            }
            DbCommands::Import(args) => {
                let stats = bomscan_core::db::import(&args.file)?;
                eprintln!("Database imported successfully.");
                eprintln!("  Source:       {}", args.file.display());
                eprintln!("  CVE records:  {}", stats.total_records);
                eprintln!("  Unique CVEs:  {}", stats.unique_cves);
                eprintln!("  Last updated: {}", stats.last_updated);
                eprintln!("  File size:    {}", stats.file_size);
                Ok(())
            }
        }
    }
}
