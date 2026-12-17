#![no_main]
//! `capfs::split_output_path` is total on any byte string, and whatever it
//! accepts splits into a parent and one normal file-name component that join
//! back into the same path. The `--badge` and `db export` arguments reach it
//! straight from the command line.
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

use bomscan_core::capfs::split_output_path;
use libfuzzer_sys::fuzz_target;

fn no_cur(p: &Path) -> Vec<PathBuf> {
    p.components()
        .filter(|c| *c != Component::CurDir)
        .map(|c| c.as_os_str().into())
        .collect()
}

fuzz_target!(|data: &[u8]| {
    let path = Path::new(OsStr::from_bytes(data));
    if let Ok((parent, name)) = split_output_path(path) {
        let bytes = name.as_bytes();
        assert!(!bytes.is_empty());
        assert!(bytes != b"." && bytes != b"..");
        assert!(!bytes.contains(&b'/'));
        assert!(!data.ends_with(b"/"));
        assert_eq!(no_cur(&parent.join(name)), no_cur(path));
    }
});
