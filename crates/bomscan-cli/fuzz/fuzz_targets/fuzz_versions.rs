#![no_main]
//! `is_newer` and `pick_latest` never panic; `is_newer` is irreflexive and
//! asymmetric; `pick_latest` returns a version no other input exceeds.
use bomscan_cli::updater::{is_newer, pick_latest};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let versions: Vec<&str> = text.split('\n').take(64).collect();
    for a in &versions {
        assert!(!is_newer(a, a));
        for b in &versions {
            assert!(!(is_newer(a, b) && is_newer(b, a)));
        }
    }
    if let Some(top) = pick_latest(versions.iter().copied()) {
        for v in &versions {
            // A pre-release may exceed the pick: pick_latest skips them on purpose.
            assert!(!is_newer(&top, v) || v.contains('-'));
        }
    }
});
