use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

use bomscan_core::models::Severity;
use bomscan_core::report::{OutputFormat, ProductMetadata};

/// bomscan - SBOM vulnerability scanner for embedded/IoT software
#[derive(Parser)]
#[command(
    name = "bomscan",
    version,
    about,
    long_about = None,
    after_help = "\
EXIT CODES:
    0    No vulnerabilities or license issues found above threshold
    1    Vulnerabilities or license issues found above threshold
    2    Error (invalid input, parse failure, network error)

UPDATE EXIT CODES (--check-update, --self-update):
    0    Up to date, update installed, or update host unreachable
         (nothing was changed)
    1    --self-update failed (no asset for this target, checksum
         mismatch, install error)
    3    --self-update refused by policy (--no-self-update or
         BOMSCAN_NO_SELF_UPDATE)
    10   --check-update: a newer release is available

SELF-UPDATE TRUST MODEL:
    The download comes over HTTPS from the GitLab release and must match
    the SHA-256 line for its file name in the bomscan-<version>-SHA256SUMS.txt
    of the same release. This is integrity, not a signature: whoever can
    rewrite the release can rewrite its checksum file too."
)]
pub struct Cli {
    /// Report whether a newer release exists, then exit
    #[arg(long, conflicts_with = "self_update", help_heading = "Update")]
    pub check_update: bool,

    /// Download and install the latest release, then exit
    #[arg(long, help_heading = "Update")]
    pub self_update: bool,

    /// Policy opt-out: refuse --self-update (env: BOMSCAN_NO_SELF_UPDATE)
    #[arg(long, help_heading = "Update")]
    pub no_self_update: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

/// The one-shot action a command line asks for before any subcommand runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateAction {
    /// `--check-update`
    Check,
    /// `--self-update`
    Install,
}

impl Cli {
    /// The update action to run first, if any. `--check-update` and
    /// `--self-update` are mutually exclusive (clap rejects both together),
    /// and either one is terminal: the subcommand, if given, does not run.
    #[must_use]
    pub const fn update_action(&self) -> Option<UpdateAction> {
        if self.check_update {
            Some(UpdateAction::Check)
        } else if self.self_update {
            Some(UpdateAction::Install)
        } else {
            None
        }
    }
}

#[derive(Subcommand)]
pub enum Commands {
    /// Scan an SBOM file for vulnerabilities and license issues
    Scan(Box<ScanArgs>),
    /// Validate SBOM format and completeness
    Validate(ValidateArgs),
    /// Manage local vulnerability database
    Db(DbArgs),
    /// Initialize bomscan in the current project (generate CI config and bomscan.toml)
    Init(InitArgs),
    /// Show version information
    Version,
}

#[derive(clap::Args)]
pub struct ScanArgs {
    /// Path to the SBOM file (SPDX or CycloneDX)
    pub file: PathBuf,

    /// Output format
    #[arg(long, short, value_enum)]
    pub format: Option<OutputFormat>,

    /// Minimum severity to report (default: medium)
    #[arg(long, default_value = "medium")]
    pub severity: SeverityFilter,

    /// Run in offline mode (use local database only)
    #[arg(long)]
    pub offline: bool,

    /// Also query NVD API 2.0 for vulnerabilities (slower, rate-limited)
    #[arg(long)]
    pub nvd: bool,

    /// Local vulnerability database to read (with --offline; default: ~/.bomscan/vuln.db)
    #[arg(long, requires = "offline")]
    pub db: Option<PathBuf>,

    /// Allow scanning with a stale local database (suppresses the >30 day error)
    #[arg(long)]
    pub allow_stale: bool,

    /// Upload scan results to bomscan server
    #[arg(long)]
    pub sync: bool,

    /// API key for server authentication (or set BOMSCAN_API_KEY env var)
    #[arg(long, env = "BOMSCAN_API_KEY")]
    pub api_key: Option<String>,

    /// bomscan server URL (or set BOMSCAN_SERVER_URL env var)
    #[arg(
        long,
        env = "BOMSCAN_SERVER_URL",
        default_value = "https://api.shieldbom.com"
    )]
    pub server: String,

    /// Write an SVG badge to this path after scanning
    #[arg(long)]
    pub badge: Option<PathBuf>,

    /// Product name for the CRA report (--format cra)
    #[arg(long, help_heading = "CRA report")]
    pub product_name: Option<String>,

    /// Product version for the CRA report (--format cra)
    #[arg(long, help_heading = "CRA report")]
    pub product_version: Option<String>,

    /// Manufacturer name for the CRA report (--format cra)
    #[arg(long, help_heading = "CRA report")]
    pub manufacturer: Option<String>,

    /// Security support period, e.g. "5 years from 2026-01-01" (--format cra)
    #[arg(long, help_heading = "CRA report")]
    pub support_period: Option<String>,

    /// How security updates are delivered to users (--format cra)
    #[arg(long, help_heading = "CRA report")]
    pub update_mechanism: Option<String>,
}

impl ScanArgs {
    pub fn severity_threshold(&self) -> Severity {
        match self.severity {
            SeverityFilter::Critical => Severity::Critical,
            SeverityFilter::High => Severity::High,
            SeverityFilter::Medium => Severity::Medium,
            SeverityFilter::Low => Severity::Low,
            SeverityFilter::None => Severity::None,
        }
    }

    pub fn product_metadata(&self) -> ProductMetadata {
        // ProductMetadata is #[non_exhaustive], so build it from Default and assign.
        let mut meta = ProductMetadata::default();
        meta.product_name = self.product_name.clone();
        meta.product_version = self.product_version.clone();
        meta.manufacturer = self.manufacturer.clone();
        meta.support_period = self.support_period.clone();
        meta.update_mechanism = self.update_mechanism.clone();
        meta
    }
}

#[derive(Clone, ValueEnum)]
pub enum SeverityFilter {
    Critical,
    High,
    Medium,
    Low,
    None,
}

#[derive(clap::Args)]
pub struct ValidateArgs {
    /// Path to the SBOM file
    pub file: PathBuf,
}

#[derive(clap::Args)]
pub struct DbArgs {
    #[command(subcommand)]
    pub command: DbCommands,
}

#[derive(Subcommand)]
pub enum DbCommands {
    /// Download/update the local vulnerability database
    Update,
    /// Show database info (last updated, entry count)
    Info,
    /// Export the local vulnerability database for transfer to air-gapped environments
    Export(DbExportArgs),
    /// Import a vulnerability database file (e.g., from an air-gapped transfer)
    Import(DbImportArgs),
}

#[derive(clap::Args)]
pub struct DbExportArgs {
    /// Output path for the exported database file
    pub output: PathBuf,
}

#[derive(clap::Args)]
pub struct DbImportArgs {
    /// Path to the database file to import
    pub file: PathBuf,
}

#[derive(clap::Args)]
pub struct InitArgs {
    /// CI platform to generate workflow for
    #[arg(long, value_enum, default_value = "github")]
    pub ci: CiPlatform,

    /// Overwrite existing files
    #[arg(long)]
    pub force: bool,

    /// Skip confirmation (non-interactive)
    #[arg(long, short = 'y')]
    pub yes: bool,
}

#[derive(Clone, ValueEnum)]
pub enum CiPlatform {
    Github,
    Gitlab,
    None,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    /// Catches duplicate long options, bad arg definitions and grouping mistakes
    /// at test time rather than on first run.
    #[test]
    fn verify_cli() {
        Cli::command().debug_assert();
    }

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("bomscan").chain(args.iter().copied()))
    }

    #[test]
    fn update_flags_parse_and_select_the_action() {
        let none = parse(&[]).unwrap();
        assert_eq!(none.update_action(), None);
        assert!(none.command.is_none());

        let check = parse(&["--check-update"]).unwrap();
        assert_eq!(check.update_action(), Some(UpdateAction::Check));

        let install = parse(&["--self-update"]).unwrap();
        assert_eq!(install.update_action(), Some(UpdateAction::Install));
        assert!(!install.no_self_update);

        let refused = parse(&["--self-update", "--no-self-update"]).unwrap();
        assert_eq!(refused.update_action(), Some(UpdateAction::Install));
        assert!(refused.no_self_update);

        let policy_only = parse(&["--no-self-update", "version"]).unwrap();
        assert_eq!(policy_only.update_action(), None);
        assert!(matches!(policy_only.command, Some(Commands::Version)));
    }

    #[test]
    fn check_and_install_together_are_rejected() {
        let err = parse(&["--check-update", "--self-update"])
            .err()
            .expect("a parse error");
        assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn update_flags_take_no_value_and_unknown_flags_fail() {
        assert!(parse(&["--check-update=yes"]).is_err());
        assert!(parse(&["--self-update", "x"]).is_err());
        assert_eq!(
            parse(&["--self-upgrade"])
                .err()
                .expect("a parse error")
                .exit_code(),
            2
        );
    }

    #[test]
    fn help_lists_the_update_flags_unconditionally() {
        let help = Cli::command().render_long_help().to_string();
        for needle in [
            "--check-update",
            "--self-update",
            "--no-self-update",
            "BOMSCAN_NO_SELF_UPDATE",
            "10   --check-update",
            "integrity, not a signature",
        ] {
            assert!(help.contains(needle), "help is missing {needle}");
        }
    }

    #[test]
    fn help_and_version_exit_zero() {
        for flag in ["--help", "-h", "--version", "-V"] {
            let err = parse(&[flag]).err().expect("a parse error");
            assert_eq!(err.exit_code(), 0, "{flag}");
        }
    }

    #[test]
    fn product_metadata_carries_every_cra_flag() {
        let cli = Cli::parse_from([
            "bomscan",
            "scan",
            "sbom.spdx.json",
            "--format",
            "cra",
            "--product-name",
            "Smart Gateway",
            "--product-version",
            "2.4.1",
            "--manufacturer",
            "Acme Industrial GmbH",
            "--support-period",
            "5 years from 2026-01-01",
            "--update-mechanism",
            "Signed OTA over HTTPS",
        ]);

        let Some(Commands::Scan(args)) = cli.command else {
            panic!("expected the scan subcommand");
        };
        let meta = args.product_metadata();

        assert_eq!(meta.product_name.as_deref(), Some("Smart Gateway"));
        assert_eq!(meta.product_version.as_deref(), Some("2.4.1"));
        assert_eq!(meta.manufacturer.as_deref(), Some("Acme Industrial GmbH"));
        assert_eq!(
            meta.support_period.as_deref(),
            Some("5 years from 2026-01-01")
        );
        assert_eq!(
            meta.update_mechanism.as_deref(),
            Some("Signed OTA over HTTPS")
        );
        assert!(meta.missing_identification().is_empty());
    }

    #[test]
    fn cra_flags_are_optional_and_report_what_is_missing() {
        let cli = Cli::parse_from(["bomscan", "scan", "sbom.spdx.json", "--format", "cra"]);
        let Some(Commands::Scan(args)) = cli.command else {
            panic!("expected the scan subcommand");
        };

        assert_eq!(
            args.product_metadata().missing_identification(),
            vec!["--product-name", "--product-version", "--manufacturer"]
        );
    }
}
