#![no_main]
//! `parse_sha256sums` is total, and any digest it returns is 64 lowercase
//! hex characters taken from a line that names exactly the asked-for file.
use bomscan_cli::updater::parse_sha256sums;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    // First line: the asset name to look up; the rest: the manifest body.
    let (name, body) = text.split_once('\n').unwrap_or((&text, ""));
    if let Some(digest) = parse_sha256sums(body, name) {
        assert_eq!(digest.len(), 64);
        assert!(digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
        assert!(body.lines().any(|line| line.contains(name)));
    }
});
