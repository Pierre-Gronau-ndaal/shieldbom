//! Transport-level tests of the self-updater: a canned `HttpClient` stands in
//! for GitLab, so `check_with` and `perform_with` run with no network.
//!
//! The harness follows `tests/custom_transport.rs` of `self_update` 1.4.0
//! (MIT): a response type over canned bytes, a client that records every
//! URL, injected through the public `http_client` setter. Re-diff it when
//! `self_update` is bumped.

use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bomscan_cli::updater::{
    asset_name, check_with, perform_with, sums_asset_name, UpdateOutcome, REPO_NAME, REPO_OWNER,
};
use self_update::http_client::{HeaderMap, HttpClient, HttpResponse};

const HOST: &str = "https://gitlab.example";
const TARGET: &str = "x86_64-unknown-linux-musl";
const NEW_BINARY: &[u8] = b"#!/bin/sh\necho bomscan 0.3.8\n";

struct Canned(Vec<u8>);

impl HttpResponse for Canned {
    fn headers(&self) -> &HeaderMap {
        static EMPTY: std::sync::OnceLock<HeaderMap> = std::sync::OnceLock::new();
        EMPTY.get_or_init(HeaderMap::new)
    }
    fn body(self: Box<Self>) -> Box<dyn Read> {
        Box::new(std::io::Cursor::new(self.0))
    }
}

/// Answers the GitLab release API and the release download links from a
/// table; anything else is a 404, and `offline` makes every request fail.
#[derive(Default)]
struct FakeGitLab {
    /// Tags in listing order (GitLab lists by date, not by version).
    tags: Vec<String>,
    /// Asset names per tag; the download URL is the standard link.
    assets: HashMap<String, Vec<String>>,
    /// Bodies served for download URLs.
    files: HashMap<String, Vec<u8>>,
    offline: bool,
    requested: Mutex<Vec<String>>,
}

fn download_url(tag: &str, file: &str) -> String {
    format!("{HOST}/{REPO_OWNER}/{REPO_NAME}/-/releases/{tag}/downloads/{file}")
}

impl FakeGitLab {
    fn release_json(&self, tag: &str) -> String {
        let links = self
            .assets
            .get(tag)
            .into_iter()
            .flatten()
            .map(|name| format!(r#"{{"name":"{name}","url":"{}"}}"#, download_url(tag, name)))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#"{{"tag_name":"{tag}","created_at":"2026-12-16T00:00:00Z","name":"{tag}","description":null,"assets":{{"links":[{links}]}}}}"#
        )
    }

    fn requested(&self) -> Vec<String> {
        self.requested.lock().unwrap().clone()
    }
}

impl HttpClient for FakeGitLab {
    fn get(
        &self,
        url: &str,
        _headers: &HeaderMap,
        _timeout: Option<Duration>,
    ) -> self_update::Result<Box<dyn HttpResponse>> {
        self.requested.lock().unwrap().push(url.to_owned());
        if self.offline {
            return Err(std::io::Error::other("connection refused").into());
        }
        if url.contains("/api/v4/") {
            let path = url.split('?').next().unwrap_or(url);
            if let Some(tag) = path.rsplit_once("/releases/").map(|(_, t)| t) {
                if !tag.is_empty() {
                    return if self.tags.iter().any(|t| t == tag) {
                        Ok(Box::new(Canned(self.release_json(tag).into_bytes())))
                    } else {
                        Err(self_update::errors::Error::http_status_error(404, url))
                    };
                }
            }
            // A single page: no `Link` header, so the listing stops here.
            let body = format!(
                "[{}]",
                self.tags
                    .iter()
                    .map(|t| self.release_json(t))
                    .collect::<Vec<_>>()
                    .join(",")
            );
            return Ok(Box::new(Canned(body.into_bytes())));
        }
        match self.files.get(url) {
            Some(body) => Ok(Box::new(Canned(body.clone()))),
            None => Err(self_update::errors::Error::http_status_error(404, url)),
        }
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(bytes))
}

/// A release `v<version>` shaped like the real one: the binary, its five
/// checksum sidecars, and the per-version SHA256SUMS.
fn publish(fake: &mut FakeGitLab, version: &str, binary: &[u8], sums_digest: Option<&str>) {
    let tag = format!("v{version}");
    let bin = asset_name(version, TARGET);
    let sums = sums_asset_name(version);
    let mut names = vec![];
    // Sidecars first, so a substring match on the triple would pick one.
    for ext in [
        ".sha-256",
        ".sha-512",
        ".sha3-512",
        ".blake3-512",
        ".shake256-512",
    ] {
        let sidecar = format!("{bin}{ext}");
        fake.files
            .insert(download_url(&tag, &sidecar), b"sidecar".to_vec());
        names.push(sidecar);
    }
    names.push(bin.clone());
    names.push(sums.clone());
    fake.files.insert(download_url(&tag, &bin), binary.to_vec());
    let digest = sums_digest.map_or_else(|| sha256_hex(binary), str::to_owned);
    fake.files.insert(
        download_url(&tag, &sums),
        format!(
            "{digest}  {bin}\n{}  bomscan-{version}-aarch64-apple-darwin\n",
            "0".repeat(64)
        )
        .into_bytes(),
    );
    fake.tags.push(tag.clone());
    fake.assets.insert(tag, names);
}

fn install_target() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bomscan");
    std::fs::write(&path, b"old binary").unwrap();
    (dir, path)
}

// --- check -----------------------------------------------------------------

#[test]
fn check_reports_a_newer_release() {
    let mut fake = FakeGitLab::default();
    publish(&mut fake, "0.3.8", NEW_BINARY, None);
    let outcome = check_with(Arc::new(fake), "0.3.7", HOST);
    assert_eq!(
        outcome,
        UpdateOutcome::Available {
            current: "0.3.7".into(),
            latest: "0.3.8".into()
        }
    );
    assert_eq!(outcome.exit_code(), 10);
}

#[test]
fn check_picks_the_semver_maximum_not_the_first_listed() {
    let mut fake = FakeGitLab::default();
    publish(&mut fake, "0.3.9", NEW_BINARY, None);
    publish(&mut fake, "0.4.0", NEW_BINARY, None);
    publish(&mut fake, "0.3.8", NEW_BINARY, None);
    let outcome = check_with(Arc::new(fake), "0.3.7", HOST);
    assert!(matches!(outcome, UpdateOutcome::Available { ref latest, .. } if latest == "0.4.0"));
}

#[test]
fn check_is_up_to_date_on_equal_older_or_no_release() {
    let mut fake = FakeGitLab::default();
    publish(&mut fake, "0.3.7", NEW_BINARY, None);
    publish(&mut fake, "0.3.6", NEW_BINARY, None);
    assert_eq!(
        check_with(Arc::new(fake), "0.3.7", HOST),
        UpdateOutcome::UpToDate {
            current: "0.3.7".into()
        }
    );
    assert_eq!(
        check_with(Arc::new(FakeGitLab::default()), "0.3.7", HOST),
        UpdateOutcome::UpToDate {
            current: "0.3.7".into()
        }
    );
}

#[test]
fn check_ignores_a_build_metadata_only_tag() {
    // semver orders build metadata, so self_update may list `0.3.7+build.2`
    // as newer than 0.3.7. It is the same release and must not be offered.
    let mut fake = FakeGitLab::default();
    publish(&mut fake, "0.3.7+build.2", NEW_BINARY, None);
    assert_eq!(
        check_with(Arc::new(fake), "0.3.7", HOST),
        UpdateOutcome::UpToDate {
            current: "0.3.7".into()
        }
    );
}

#[test]
fn perform_ignores_an_oversized_manifest_tail() {
    // The manifest is read up to 64 KiB; a line past that is not seen.
    let mut fake = FakeGitLab::default();
    publish(&mut fake, "0.3.8", NEW_BINARY, None);
    let sums_url = download_url("v0.3.8", &sums_asset_name("0.3.8"));
    let real = fake.files.remove(&sums_url).unwrap();
    let mut padded = vec![b'#'; 64 * 1024];
    padded.push(b'\n');
    padded.extend_from_slice(&real);
    fake.files.insert(sums_url, padded);
    let (_dir, path) = install_target();

    let err = perform_with(Arc::new(fake), "0.3.7", HOST, TARGET, Some(&path)).unwrap_err();
    assert!(err.to_string().contains("refusing to install"), "{err}");
    assert_eq!(std::fs::read(&path).unwrap(), b"old binary");
}

#[test]
fn check_never_offers_a_prerelease() {
    let mut fake = FakeGitLab::default();
    publish(&mut fake, "0.4.0-rc.1", NEW_BINARY, None);
    assert!(matches!(
        check_with(Arc::new(fake), "0.3.7", HOST),
        UpdateOutcome::UpToDate { .. }
    ));
}

#[test]
fn check_turns_a_network_failure_into_unreachable() {
    let fake = FakeGitLab {
        offline: true,
        ..FakeGitLab::default()
    };
    let outcome = check_with(Arc::new(fake), "0.3.7", HOST);
    assert!(
        matches!(outcome, UpdateOutcome::Unreachable { .. }),
        "{outcome:?}"
    );
    assert_eq!(outcome.exit_code(), 0);
}

// --- perform ---------------------------------------------------------------

#[test]
fn perform_installs_the_exact_asset_after_the_checksum_matches() {
    let mut fake = FakeGitLab::default();
    publish(&mut fake, "0.3.8", NEW_BINARY, None);
    let fake = Arc::new(fake);
    let (_dir, path) = install_target();

    let outcome = perform_with(fake.clone(), "0.3.7", HOST, TARGET, Some(&path)).unwrap();

    assert_eq!(
        outcome,
        UpdateOutcome::Updated {
            from: "0.3.7".into(),
            to: "0.3.8".into()
        }
    );
    assert_eq!(std::fs::read(&path).unwrap(), NEW_BINARY);
    let urls = fake.requested();
    assert!(
        urls.iter()
            .all(|u| !u.contains(".sha-256") && !u.contains(".shake256")),
        "a sidecar was downloaded: {urls:?}"
    );
    assert!(urls.iter().any(|u| u.ends_with(&sums_asset_name("0.3.8"))));
}

#[test]
fn perform_rejects_a_checksum_mismatch_and_leaves_the_binary() {
    let mut fake = FakeGitLab::default();
    publish(&mut fake, "0.3.8", NEW_BINARY, Some(&"a".repeat(64)));
    let (_dir, path) = install_target();

    let err = perform_with(Arc::new(fake), "0.3.7", HOST, TARGET, Some(&path)).unwrap_err();

    assert!(
        err.to_string().to_lowercase().contains("checksum"),
        "unexpected error: {err}"
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"old binary");
}

#[test]
fn perform_refuses_when_the_manifest_has_no_line_for_the_target() {
    let mut fake = FakeGitLab::default();
    publish(&mut fake, "0.3.8", NEW_BINARY, None);
    let (_dir, path) = install_target();

    let err = perform_with(
        Arc::new(fake),
        "0.3.7",
        HOST,
        "riscv64gc-unknown-linux-gnu",
        Some(&path),
    )
    .unwrap_err();

    assert!(err.to_string().contains("refusing to install"), "{err}");
    assert_eq!(std::fs::read(&path).unwrap(), b"old binary");
}

#[test]
fn perform_fails_when_only_sidecars_match_the_triple() {
    let mut fake = FakeGitLab::default();
    publish(&mut fake, "0.3.8", NEW_BINARY, None);
    // Drop the binary from the release, keep its sidecars and the manifest.
    let bin = asset_name("0.3.8", TARGET);
    fake.assets.get_mut("v0.3.8").unwrap().retain(|n| *n != bin);
    let fake = Arc::new(fake);
    let (_dir, path) = install_target();

    assert!(perform_with(fake.clone(), "0.3.7", HOST, TARGET, Some(&path)).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"old binary");
    assert!(fake.requested().iter().all(|u| !u.contains(".sha-")));
}

#[test]
fn perform_is_a_no_op_when_up_to_date() {
    let mut fake = FakeGitLab::default();
    publish(&mut fake, "0.3.7", NEW_BINARY, None);
    let (_dir, path) = install_target();

    assert_eq!(
        perform_with(Arc::new(fake), "0.3.7", HOST, TARGET, Some(&path)).unwrap(),
        UpdateOutcome::UpToDate {
            current: "0.3.7".into()
        }
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"old binary");
}

#[test]
fn perform_reports_a_network_failure_as_an_error() {
    let fake = FakeGitLab {
        offline: true,
        ..FakeGitLab::default()
    };
    let (_dir, path) = install_target();
    assert!(perform_with(Arc::new(fake), "0.3.7", HOST, TARGET, Some(&path)).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"old binary");
}
