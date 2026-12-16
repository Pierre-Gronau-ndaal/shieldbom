//! End-to-end self-update against the real GitLab release host.
//!
//! The tests pretend to be bomscan 0.3.5, so the published 0.3.6 release (or
//! any newer one) is an update. The install goes to a scratch file, never
//! over the test binary. They need network access and are ignored by
//! default. Run them with:
//!
//! ```bash
//! cargo test -p bomscan --test updater_live -- --ignored
//! ```

use bomscan_cli::updater::{
    check_with, default_client, perform_with, UpdateOutcome, DEFAULT_HOST, KNOWN_TARGETS,
};

#[test]
#[ignore = "needs network access to gitlab.com"]
fn live_check_finds_a_release_newer_than_0_3_5() {
    let outcome =
        std::thread::spawn(|| check_with(default_client().unwrap(), "0.3.5", DEFAULT_HOST))
            .join()
            .unwrap();
    assert!(
        matches!(outcome, UpdateOutcome::Available { .. }),
        "{outcome:?}"
    );
}

#[test]
#[ignore = "needs network access to gitlab.com"]
fn live_install_downloads_verifies_and_runs_the_release() {
    let target = self_update::get_target();
    if !KNOWN_TARGETS.contains(&target) {
        eprintln!("skipped: no release asset for {target}");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(if cfg!(windows) {
        "bomscan.exe"
    } else {
        "bomscan"
    });
    std::fs::write(&path, b"placeholder").unwrap();

    let install = path.clone();
    let outcome = std::thread::spawn(move || {
        perform_with(
            default_client()?,
            "0.3.5",
            DEFAULT_HOST,
            target,
            Some(&install),
        )
    })
    .join()
    .unwrap()
    .unwrap();

    let UpdateOutcome::Updated { to, .. } = outcome else {
        panic!("expected an update, got {outcome:?}");
    };
    // Installing to another path is a plain move, which keeps the download's
    // 0644 mode. Replacing the running executable goes through self-replace,
    // which copies the old executable's permissions (self-replace 1.5.1,
    // src/unix.rs). Do here what self-replace does.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let out = std::process::Command::new(&path)
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        format!("bomscan {to}")
    );
}
