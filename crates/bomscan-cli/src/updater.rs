//! Self-update from the bomscan GitLab release host.
//!
//! `--check-update` reports whether a newer release exists. `--self-update`
//! downloads the binary for the running target triple, verifies it against the
//! `bomscan-<version>-SHA256SUMS.txt` published in the same release, and
//! atomically replaces the running executable.
//!
//! Self-update is always compiled in. It is never behind a cargo feature; an
//! operator turns it off at run time with `--no-self-update` or
//! `BOMSCAN_NO_SELF_UPDATE`.
//!
//! # Trust model
//!
//! The binary is fetched over HTTPS with bomscan's own TLS policy (rustls,
//! *ring*, bundled Mozilla roots; see `bomscan_core::http`) from
//! `gitlab.com/vPierre/ndaal_public_bomscan`. Its SHA-256 must match the line
//! for exactly that file name in the `SHA256SUMS` file of the same release.
//! That proves the download matches the manifest and was not corrupted or
//! swapped within the release. It is **not** a signature: whoever can rewrite
//! the binary at the source can also rewrite the manifest. The release
//! pipeline ships checksums, not signatures, so checksums are the honest
//! ceiling.
//!
//! # Pure functions and IO
//!
//! [`asset_name`], [`sums_asset_name`], [`is_newer`], [`pick_latest`],
//! [`parse_sha256sums`], [`env_flag_on`], [`self_update_disabled`] and
//! [`redirect_allowed`] do no IO; they carry unit tests and proptest
//! invariants. [`check`] and [`perform`] go through `self_update`'s
//! [`HttpClient`] seam, so the tests drive [`check_with`] and
//! [`perform_with`] with a canned transport and no network.
//!
//! # Filesystem
//!
//! This module opens no file itself: `self_update` stages the download next to
//! the executable and replaces it with `self-replace`. Remote asset names are
//! only ever compared for exact equality with [`asset_name`] and are never
//! joined onto a path, so the cap-std confinement rule of the
//! rust-self-update skill has nothing to confine here.

use std::fmt;
use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use self_update::errors::Error as SuError;
use self_update::http_client::{HeaderMap, HttpClient, ReqwestClient};
use self_update::{Checksum, ReleaseAsset};

/// GitLab namespace that hosts the releases.
pub const REPO_OWNER: &str = "vPierre";
/// GitLab project that hosts the releases.
pub const REPO_NAME: &str = "ndaal_public_bomscan";
/// The installed binary name; the prefix of every release asset.
pub const BIN_NAME: &str = "bomscan";
/// GitLab host (scheme and host only; `self_update` appends `/api/v4/…`).
pub const DEFAULT_HOST: &str = "https://gitlab.com";
/// Environment variable that turns self-update off (same as `--no-self-update`).
pub const NO_SELF_UPDATE_ENV: &str = "BOMSCAN_NO_SELF_UPDATE";

/// The six target triples `release/build_release_targets.sh` builds. The
/// Windows triples are asymmetric on purpose (`gnu` and `gnullvm`).
pub const KNOWN_TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-musl",
    "aarch64-unknown-linux-musl",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-gnu",
    "aarch64-pc-windows-gnullvm",
];

/// Exit code: up to date, update installed, help or version.
pub const EXIT_OK: i32 = 0;
/// Exit code: `--self-update` failed (no asset, checksum mismatch, install error).
pub const EXIT_UPDATE_FAILED: i32 = 1;
/// Exit code: `--self-update` refused by policy.
pub const EXIT_DISABLED_BY_POLICY: i32 = 3;
/// Exit code: `--check-update` found a newer release.
pub const EXIT_UPDATE_AVAILABLE: i32 = 10;

/// Largest download accepted. The release binaries are about 7 MiB.
const MAX_DOWNLOAD: u64 = 64 * 1024 * 1024;
/// Largest checksum manifest accepted.
const MAX_SUMS: u64 = 64 * 1024;
/// Redirect budget: GitLab release links redirect to object storage.
const MAX_REDIRECTS: usize = 5;
/// Connect and response-header timeout for each request.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// Whole-request timeout, which bounds the body download too.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);

// ---------------------------------------------------------------------------
// Pure functions
// ---------------------------------------------------------------------------

/// The exact release asset name for `version` and `triple`:
/// `bomscan-<version>-<triple>`, plus `.exe` for a Windows triple. This is the
/// name `release/build_release_targets.sh` writes and the
/// `[package.metadata.binstall]` template renders.
#[must_use]
pub fn asset_name(version: &str, triple: &str) -> String {
    let ext = if triple.contains("-windows-") {
        ".exe"
    } else {
        ""
    };
    format!("{BIN_NAME}-{version}-{triple}{ext}")
}

/// The per-version checksum manifest attached to each release.
#[must_use]
pub fn sums_asset_name(version: &str) -> String {
    format!("{BIN_NAME}-{version}-SHA256SUMS.txt")
}

/// Parse a version or tag (leading `v` allowed). Build metadata is dropped:
/// semver gives it no precedence, so `1.0.0+a` and `1.0.0+b` are the same
/// release.
fn parse_version(v: &str) -> Option<semver::Version> {
    let v = v.trim();
    let mut version = semver::Version::parse(v.strip_prefix('v').unwrap_or(v)).ok()?;
    version.build = semver::BuildMetadata::EMPTY;
    Some(version)
}

/// Is `latest` a strictly greater semantic version than `current`?
///
/// Equal, older and unparsable versions all give `false`: bomscan never
/// downgrades, and a version it cannot read is not an update. Build metadata
/// is ignored.
#[must_use]
pub fn is_newer(current: &str, latest: &str) -> bool {
    match (parse_version(current), parse_version(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

/// The highest stable version in `versions` (leading `v` stripped).
///
/// GitLab lists releases by date, not by version, so the first entry is not
/// necessarily the newest. Pre-releases and unparsable tags are skipped: a
/// stable install is never offered a release candidate.
#[must_use]
pub fn pick_latest<'a, I: IntoIterator<Item = &'a str>>(versions: I) -> Option<String> {
    versions
        .into_iter()
        .filter_map(parse_version)
        .filter(|v| v.pre.is_empty())
        .max()
        .map(|v| v.to_string())
}

/// The lowercase SHA-256 for exactly `asset` in a `shasum -a 256` style body
/// (`<64 hex>`, white space, file name; one entry per line).
///
/// Blank lines, `#` comments, CRLF line ends and the GNU binary marker `*` are
/// accepted. A digest that is not 64 hex characters is skipped. A file name
/// that only shares a prefix or suffix with `asset` never matches. Total: no
/// panic on any input.
#[must_use]
pub fn parse_sha256sums(body: &str, asset: &str) -> Option<String> {
    body.lines().find_map(|line| {
        // Blank lines and `#` comments fail the 64-hex check below, so they
        // need no branch of their own.
        let (hex, rest) = line.trim().split_once(char::is_whitespace)?;
        if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let name = rest.trim_start();
        let name = name.strip_prefix('*').unwrap_or(name).trim_end();
        (name == asset).then(|| hex.to_ascii_lowercase())
    })
}

/// Read a boolean environment value: `1`, `true`, `yes` and `on` (any case)
/// are true; everything else, the empty string included, is false.
#[must_use]
pub fn env_flag_on(value: Option<&str>) -> bool {
    value.is_some_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

/// Is self-update turned off by policy? True when `--no-self-update` is given
/// or when [`NO_SELF_UPDATE_ENV`] holds a true value ([`env_flag_on`]).
#[must_use]
pub fn self_update_disabled(flag: bool, env_value: Option<&str>) -> bool {
    flag || env_flag_on(env_value)
}

/// May a redirect be followed? Only to `https` and only within
/// five hops (`MAX_REDIRECTS`): a downgrade to `http` is refused.
#[must_use]
pub fn redirect_allowed(scheme: &str, previous_hops: usize) -> bool {
    scheme.eq_ignore_ascii_case("https") && previous_hops < MAX_REDIRECTS
}

// ---------------------------------------------------------------------------
// Outcomes
// ---------------------------------------------------------------------------

/// The result of `--check-update` or `--self-update`, ready to print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateOutcome {
    /// The running version is the newest stable release, or newer.
    UpToDate {
        /// The running version.
        current: String,
    },
    /// A newer release exists (`--check-update` only; nothing installed).
    Available {
        /// The running version.
        current: String,
        /// The newest stable release.
        latest: String,
    },
    /// The executable was replaced with a newer release.
    Updated {
        /// The version before the update.
        from: String,
        /// The version now installed.
        to: String,
    },
    /// The update host could not be reached; nothing was changed.
    Unreachable {
        /// What failed.
        reason: String,
    },
    /// `--self-update` refused by `--no-self-update` or the environment.
    DisabledByPolicy,
}

impl UpdateOutcome {
    /// The process exit code for this outcome.
    #[must_use]
    pub const fn exit_code(&self) -> i32 {
        match self {
            Self::UpToDate { .. } | Self::Updated { .. } | Self::Unreachable { .. } => EXIT_OK,
            Self::Available { .. } => EXIT_UPDATE_AVAILABLE,
            Self::DisabledByPolicy => EXIT_DISABLED_BY_POLICY,
        }
    }
}

impl fmt::Display for UpdateOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let target = running_target();
        match self {
            Self::UpToDate { current } => {
                write!(f, "{BIN_NAME} {current} ({target}): up to date")
            }
            Self::Available { current, latest } => write!(
                f,
                "{BIN_NAME} {current} ({target}): update available -> {latest}; \
                 run `{BIN_NAME} --self-update` to install it"
            ),
            Self::Updated { from, to } => {
                write!(f, "{BIN_NAME} ({target}): updated {from} -> {to}")
            }
            Self::Unreachable { reason } => write!(
                f,
                "could not reach the update host ({reason}); nothing was changed"
            ),
            Self::DisabledByPolicy => write!(
                f,
                "self-update is disabled by policy (--no-self-update / {NO_SELF_UPDATE_ENV})"
            ),
        }
    }
}

// ---------------------------------------------------------------------------
// Entry points
// ---------------------------------------------------------------------------

/// Report whether a newer release exists. A network failure gives
/// [`UpdateOutcome::Unreachable`], never an error, so a script that checks
/// does not break.
#[must_use]
pub fn check() -> UpdateOutcome {
    on_own_thread(|| match default_client() {
        Ok(client) => check_with(client, current_version(), DEFAULT_HOST),
        Err(e) => UpdateOutcome::Unreachable {
            reason: e.to_string(),
        },
    })
    .unwrap_or_else(|| UpdateOutcome::Unreachable {
        reason: "the update worker thread panicked".to_owned(),
    })
}

/// Download, verify and install the newest stable release, unless `disabled`.
///
/// # Errors
///
/// Returns an error when the host is unreachable, the release has no asset
/// or no checksum line for this target, the checksum does not match, or the
/// executable cannot be replaced.
pub fn perform(disabled: bool) -> Result<UpdateOutcome, SuError> {
    if disabled {
        return Ok(UpdateOutcome::DisabledByPolicy);
    }
    on_own_thread(|| {
        perform_with(
            default_client()?,
            current_version(),
            DEFAULT_HOST,
            running_target(),
            None,
        )
    })
    .unwrap_or_else(|| Err(io_error("the update worker thread panicked")))
}

/// Run `f` on a fresh OS thread and join it. `reqwest::blocking` panics when
/// it runs inside a tokio runtime, and `main` is `#[tokio::main]`.
fn on_own_thread<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    std::thread::spawn(f).join().ok()
}

// ---------------------------------------------------------------------------
// Seams for tests: an injected transport, no network
// ---------------------------------------------------------------------------

/// The check decision over an injected transport.
#[must_use]
pub fn check_with(client: Arc<dyn HttpClient>, current: &str, host: &str) -> UpdateOutcome {
    match latest_version(client, host, current) {
        Ok(Some(latest)) if is_newer(current, &latest) => UpdateOutcome::Available {
            current: current.to_owned(),
            latest,
        },
        Ok(_) => UpdateOutcome::UpToDate {
            current: current.to_owned(),
        },
        Err(e) => UpdateOutcome::Unreachable {
            reason: e.to_string(),
        },
    }
}

/// The install flow over an injected transport. `install_path` is `None` to
/// replace the running executable; the tests pass a scratch file instead.
///
/// # Errors
///
/// See [`perform`].
pub fn perform_with(
    client: Arc<dyn HttpClient>,
    current: &str,
    host: &str,
    target: &str,
    install_path: Option<&std::path::Path>,
) -> Result<UpdateOutcome, SuError> {
    let Some(latest) = latest_version(Arc::clone(&client), host, current)? else {
        return Ok(UpdateOutcome::UpToDate {
            current: current.to_owned(),
        });
    };
    if !is_newer(current, &latest) {
        return Ok(UpdateOutcome::UpToDate {
            current: current.to_owned(),
        });
    }

    // Pin the expected SHA-256 of OUR asset from the manifest in the same
    // release before anything is downloaded.
    let asset = asset_name(&latest, target);
    let sums = fetch_text(
        &client,
        &release_download_url(host, &latest, &sums_asset_name(&latest)),
    )?;
    let expected = parse_sha256sums(&sums, &asset).ok_or_else(|| {
        io_error(&format!(
            "the release SHA256SUMS has no line for {asset}; \
             refusing to install an unverified binary"
        ))
    })?;

    let wanted = asset.clone();
    let mut builder = self_update::backends::gitlab::Update::configure();
    if let Some(path) = install_path {
        builder.bin_install_path(path);
    }
    let status = builder
        .host(host)
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .bin_name(BIN_NAME)
        .target(target)
        .current_version(current)
        // Install exactly the release whose checksum was just read.
        .release_tag(format!("v{latest}"))
        // Exact file name only. The default substring match on the target
        // triple would also hit the `.sha-256` … `.shake256-512` sidecars
        // that the release carries for every binary.
        .asset_matcher(move |assets: &[ReleaseAsset]| {
            assets.iter().find(|a| a.name() == wanted).cloned()
        })
        .verify_checksum(Checksum::Sha256(expected))
        .max_download_size(MAX_DOWNLOAD)
        .unattended()
        .http_client(client)
        .build()?
        .update()?;

    Ok(if status.is_updated() {
        UpdateOutcome::Updated {
            from: current.to_owned(),
            to: status.version().to_owned(),
        }
    } else {
        UpdateOutcome::UpToDate {
            current: current.to_owned(),
        }
    })
}

/// The newest stable release newer than `current`, or `None`.
fn latest_version(
    client: Arc<dyn HttpClient>,
    host: &str,
    current: &str,
) -> Result<Option<String>, SuError> {
    let releases = self_update::backends::gitlab::Update::configure()
        .host(host)
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .bin_name(BIN_NAME)
        .current_version(current)
        .http_client(client)
        .build()?
        .get_newer_releases();
    match releases {
        Ok(list) => Ok(pick_latest(list.all().iter().map(|r| r.version()))),
        Err(SuError::NoReleaseFound { .. }) => Ok(None),
        Err(e) => Err(e),
    }
}

/// The download link GitLab serves for a release asset.
fn release_download_url(host: &str, version: &str, file: &str) -> String {
    format!("{host}/{REPO_OWNER}/{REPO_NAME}/-/releases/v{version}/downloads/{file}")
}

/// GET `url` and return its body as text, at most [`MAX_SUMS`] bytes.
fn fetch_text(client: &Arc<dyn HttpClient>, url: &str) -> Result<String, SuError> {
    let response = client.get(url, &HeaderMap::new(), Some(REQUEST_TIMEOUT))?;
    let mut body = String::new();
    response
        .body()
        .take(MAX_SUMS)
        .read_to_string(&mut body)
        .map_err(SuError::from)?;
    Ok(body)
}

/// The blocking reqwest client with bomscan's TLS policy, wrapped for
/// `self_update`. Redirects are followed only to `https`. Build it off any
/// tokio worker thread.
///
/// # Errors
///
/// Returns an error when the TLS roots or the client cannot be built.
pub fn default_client() -> Result<Arc<dyn HttpClient>, SuError> {
    let client = bomscan_core::http::blocking_client_builder()
        .map_err(|e| io_error(&format!("{e:#}")))?
        .user_agent(concat!("bomscan/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(REQUEST_TIMEOUT)
        .timeout(DOWNLOAD_TIMEOUT)
        .https_only(true)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if redirect_allowed(attempt.url().scheme(), attempt.previous().len()) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()
        .map_err(|e| io_error(&format!("cannot build the HTTP client: {e}")))?;
    Ok(Arc::new(ReqwestClient::from(client)))
}

/// The running binary's version.
const fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// The running binary's target triple.
fn running_target() -> &'static str {
    self_update::get_target()
}

/// A `self_update` error that wraps an I/O error with `msg`.
fn io_error(msg: &str) -> SuError {
    SuError::from(std::io::Error::other(msg.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn asset_name_for_every_known_target() {
        for triple in KNOWN_TARGETS {
            let name = asset_name("0.3.7", triple);
            assert!(name.starts_with("bomscan-0.3.7-"), "{name}");
            assert!(name.contains(triple), "{name}");
            assert_eq!(name.ends_with(".exe"), triple.contains("windows"), "{name}");
            assert!(!name.contains('/') && !name.contains(".."), "{name}");
        }
        assert_eq!(
            asset_name("0.3.7", "aarch64-pc-windows-gnullvm"),
            "bomscan-0.3.7-aarch64-pc-windows-gnullvm.exe"
        );
        assert_eq!(
            asset_name("0.3.7", "x86_64-unknown-linux-musl"),
            "bomscan-0.3.7-x86_64-unknown-linux-musl"
        );
    }

    /// The binstall template in Cargo.toml must render the same names, or
    /// `cargo binstall` and `--self-update` disagree on the file.
    #[test]
    fn binstall_template_matches_asset_name() {
        let manifest = include_str!("../Cargo.toml");
        let template = manifest
            .lines()
            .find_map(|l| l.strip_prefix("pkg-url = \""))
            .and_then(|l| l.strip_suffix('"'))
            .expect("pkg-url in [package.metadata.binstall]");
        for triple in KNOWN_TARGETS {
            let ext = if triple.contains("windows") {
                ".exe"
            } else {
                ""
            };
            let rendered = template
                .replace("{repo}", "R")
                .replace("{version}", "0.3.7")
                .replace("{name}", BIN_NAME)
                .replace("{target}", triple)
                .replace("{binary-ext}", ext);
            assert_eq!(
                rendered,
                format!(
                    "R/-/releases/v0.3.7/downloads/{}",
                    asset_name("0.3.7", triple)
                )
            );
            assert_eq!(
                release_download_url("R", "0.3.7", &asset_name("0.3.7", triple)),
                rendered.replacen('R', &format!("R/{REPO_OWNER}/{REPO_NAME}"), 1)
            );
        }
    }

    #[test]
    fn sums_asset_name_matches_the_release_script() {
        assert_eq!(sums_asset_name("0.3.6"), "bomscan-0.3.6-SHA256SUMS.txt");
    }

    #[test]
    fn is_newer_cases() {
        assert!(!is_newer("0.3.7", "0.3.7"));
        assert!(is_newer("0.3.7", "0.3.8"));
        assert!(is_newer("0.3.7", "0.4.0"));
        assert!(is_newer("0.3.7", "1.0.0"));
        assert!(!is_newer("0.3.7", "0.3.6"));
        assert!(is_newer("v0.3.7", "v0.3.8"));
        assert!(is_newer("0.3.7", "v0.3.8"));
        assert!(is_newer("0.3.8-rc.1", "0.3.8"));
        assert!(!is_newer("0.3.8", "0.3.8-rc.1"));
        assert!(!is_newer("0.3.7", "0.3.7+build.5"));
        assert!(!is_newer("0.3.7", "garbage"));
        assert!(!is_newer("garbage", "0.3.8"));
        assert!(!is_newer("", ""));
        assert!(!is_newer("0.3.7", "vv0.3.8"));
        assert!(!is_newer("0.3.7", "\x0cv0.3.8x"));
    }

    #[test]
    fn pick_latest_takes_the_semver_maximum_not_the_first() {
        assert_eq!(
            pick_latest(["0.3.7", "0.4.0", "0.3.9"]).as_deref(),
            Some("0.4.0")
        );
        assert_eq!(
            pick_latest(["v0.3.7", "v0.3.10"]).as_deref(),
            Some("0.3.10")
        );
    }

    #[test]
    fn pick_latest_skips_prereleases_and_junk() {
        assert_eq!(
            pick_latest(["0.5.0-rc.1", "0.4.0", "nightly"]).as_deref(),
            Some("0.4.0")
        );
        assert_eq!(pick_latest(["0.5.0-rc.1"]), None);
        assert_eq!(pick_latest(Vec::<&str>::new()), None);
    }

    const HEX: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

    #[test]
    fn sha256sums_exact_hit() {
        let body = format!("{HEX}  bomscan-0.3.7-x86_64-apple-darwin\n");
        assert_eq!(
            parse_sha256sums(&body, "bomscan-0.3.7-x86_64-apple-darwin").as_deref(),
            Some(HEX)
        );
    }

    #[test]
    fn sha256sums_near_misses_never_match() {
        let body = format!(
            "{HEX}  bomscan-0.3.7-x86_64-apple-darwin.sha-256\n\
             {HEX}  xbomscan-0.3.7-x86_64-apple-darwin\n\
             {HEX}  bomscan-0.3.7-x86_64-apple-darwi\n"
        );
        assert_eq!(
            parse_sha256sums(&body, "bomscan-0.3.7-x86_64-apple-darwin"),
            None
        );
    }

    #[test]
    fn sha256sums_accepts_the_usual_variants() {
        let upper = HEX.to_ascii_uppercase();
        let body = format!(
            "# comment\r\n\r\n{upper} *bomscan-a\r\n{HEX}\tbomscan-b\n{HEX}     bomscan-c  \n"
        );
        assert_eq!(parse_sha256sums(&body, "bomscan-a").as_deref(), Some(HEX));
        assert_eq!(parse_sha256sums(&body, "bomscan-b").as_deref(), Some(HEX));
        assert_eq!(parse_sha256sums(&body, "bomscan-c").as_deref(), Some(HEX));
    }

    #[test]
    fn sha256sums_rejects_bad_digests() {
        let short = &HEX[..63];
        let body = format!("{short}  a\n{HEX}0  b\n{}  c\n", "z".repeat(64));
        assert_eq!(parse_sha256sums(&body, "a"), None);
        assert_eq!(parse_sha256sums(&body, "b"), None);
        assert_eq!(parse_sha256sums(&body, "c"), None);
        assert_eq!(parse_sha256sums("", "a"), None);
    }

    #[test]
    fn sha256sums_first_duplicate_wins() {
        let other = "a".repeat(64);
        let body = format!("{HEX}  a\n{other}  a\n");
        assert_eq!(parse_sha256sums(&body, "a").as_deref(), Some(HEX));
    }

    #[test]
    fn env_flag_values() {
        for on in ["1", "true", "TRUE", "yes", "On", " on "] {
            assert!(env_flag_on(Some(on)), "{on}");
        }
        for off in ["", "0", "false", "no", "off", "garbage", "2"] {
            assert!(!env_flag_on(Some(off)), "{off}");
        }
        assert!(!env_flag_on(None));
    }

    #[test]
    fn policy_flag_and_env() {
        assert!(!self_update_disabled(false, None));
        assert!(self_update_disabled(true, None));
        assert!(self_update_disabled(false, Some("1")));
        assert!(self_update_disabled(true, Some("0")));
        assert!(!self_update_disabled(false, Some("0")));
        assert!(!self_update_disabled(false, Some("")));
    }

    #[test]
    fn redirects_https_only_and_bounded() {
        assert!(redirect_allowed("https", 0));
        assert!(redirect_allowed("HTTPS", 4));
        assert!(!redirect_allowed("https", 5));
        assert!(!redirect_allowed("http", 0));
        assert!(!redirect_allowed("ftp", 0));
        assert!(!redirect_allowed("", 0));
    }

    #[test]
    fn exit_codes_follow_the_contract() {
        let c = || "0.3.7".to_owned();
        assert_eq!(UpdateOutcome::UpToDate { current: c() }.exit_code(), 0);
        assert_eq!(UpdateOutcome::Updated { from: c(), to: c() }.exit_code(), 0);
        assert_eq!(UpdateOutcome::Unreachable { reason: c() }.exit_code(), 0);
        assert_eq!(
            UpdateOutcome::Available {
                current: c(),
                latest: c()
            }
            .exit_code(),
            10
        );
        assert_eq!(UpdateOutcome::DisabledByPolicy.exit_code(), 3);
    }

    #[test]
    fn messages_name_versions_and_mechanism() {
        let available = UpdateOutcome::Available {
            current: "0.3.7".into(),
            latest: "0.3.8".into(),
        }
        .to_string();
        assert!(available.contains("0.3.7") && available.contains("0.3.8"));
        assert!(available.contains(self_update::get_target()));
        assert!(!self_update::get_target().is_empty());
        let policy = UpdateOutcome::DisabledByPolicy.to_string();
        assert!(policy.contains("--no-self-update") && policy.contains(NO_SELF_UPDATE_ENV));
        let unreachable = UpdateOutcome::Unreachable {
            reason: "timed out".into(),
        }
        .to_string();
        assert!(unreachable.contains("timed out") && unreachable.contains("nothing was changed"));
    }

    #[test]
    fn running_identity_is_the_crate_and_target() {
        assert_eq!(current_version(), env!("CARGO_PKG_VERSION"));
        assert_eq!(running_target(), self_update::get_target());
    }

    #[test]
    fn download_limits_are_pinned() {
        // The release binaries are about 7 MiB; a manifest is a few hundred
        // bytes. Change these on purpose, not by accident.
        assert_eq!(MAX_DOWNLOAD, 64 * 1024 * 1024);
        assert_eq!(MAX_SUMS, 64 * 1024);
        assert_eq!(MAX_REDIRECTS, 5);
    }

    #[test]
    fn on_own_thread_returns_the_value_and_contains_a_panic() {
        assert_eq!(on_own_thread(|| 42), Some(42));
        assert_eq!(on_own_thread(|| -> i32 { panic!("boom") }), None);
    }

    #[test]
    fn perform_refuses_by_policy_without_network() {
        assert_eq!(perform(true).unwrap(), UpdateOutcome::DisabledByPolicy);
    }

    proptest! {
        #[test]
        fn parse_sha256sums_is_total(body in ".*", name in ".*") {
            let _ = parse_sha256sums(&body, &name);
        }

        #[test]
        fn parse_sha256sums_round_trips(
            digest in "[0-9a-fA-F]{64}",
            name in "[A-Za-z0-9._-]{1,40}",
            noise in proptest::collection::vec("[A-Za-z0-9._-]{1,40}", 0..5),
        ) {
            let mut body = String::new();
            for n in noise.iter().filter(|n| **n != name) {
                body.push_str(&format!("{}  {n}\n", "0".repeat(64)));
            }
            body.push_str(&format!("{digest}  {name}\n"));
            prop_assert_eq!(parse_sha256sums(&body, &name), Some(digest.to_ascii_lowercase()));
        }

        #[test]
        fn is_newer_is_irreflexive_and_asymmetric(
            a in (0u64..50, 0u64..50, 0u64..50),
            b in (0u64..50, 0u64..50, 0u64..50),
        ) {
            let a = format!("{}.{}.{}", a.0, a.1, a.2);
            let b = format!("{}.{}.{}", b.0, b.1, b.2);
            prop_assert!(!is_newer(&a, &a));
            prop_assert!(!(is_newer(&a, &b) && is_newer(&b, &a)));
        }

        #[test]
        fn is_newer_never_panics(a in ".*", b in ".*") {
            let _ = is_newer(&a, &b);
        }

        #[test]
        fn pick_latest_is_an_upper_bound(
            vs in proptest::collection::vec((0u64..20, 0u64..20, 0u64..20), 1..8),
        ) {
            let vs: Vec<String> = vs.iter().map(|(a, b, c)| format!("{a}.{b}.{c}")).collect();
            let top = pick_latest(vs.iter().map(String::as_str)).unwrap();
            prop_assert!(vs.contains(&top));
            for v in &vs {
                prop_assert!(!is_newer(&top, v));
            }
        }

        #[test]
        fn asset_name_never_has_a_path_separator(
            v in "[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}",
            i in 0usize..KNOWN_TARGETS.len(),
        ) {
            let name = asset_name(&v, KNOWN_TARGETS[i]);
            prop_assert!(!name.contains('/') && !name.contains('\\') && !name.contains('\0'));
        }

        #[test]
        fn env_flag_on_matches_the_word_list(s in ".*") {
            let expected = matches!(
                s.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            );
            prop_assert_eq!(env_flag_on(Some(&s)), expected);
        }
    }
}
