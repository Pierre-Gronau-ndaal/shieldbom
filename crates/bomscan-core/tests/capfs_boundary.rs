//! Gate from `skills/rust-path-security` ("CI gates"): the capability
//! boundary stays where it is.
//!
//! Over the non-test part of every `crates/*/src/**/*.rs` file (the text
//! before the first `#[cfg(test)]`):
//!
//! 1. `std::fs::` or `use std::fs` only on a line that says why, with an
//!    `// allow-std-fs: <reason>` comment.
//! 2. No ambient write helper (`fs::write`, `fs::copy`, `fs::rename`,
//!    `fs::create_dir*`, `fs::remove_*`, `File::create`, `fs::OpenOptions`):
//!    writes go through `bomscan_core::capfs`.
//! 3. `ambient_authority` only in `bomscan-core/src/capfs.rs`, the one trust
//!    boundary.
//! 4. No `tempfile::` and no `walkdir::` in product code: use `cap-tempfile`
//!    and `Dir::entries`.

use std::path::{Path, PathBuf};

fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// `(file, line number, line)` for the product code of every crate.
fn product_lines() -> Vec<(PathBuf, usize, String)> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    for krate in std::fs::read_dir(crates).unwrap() {
        let src = krate.unwrap().path().join("src");
        if src.is_dir() {
            rust_sources(&src, &mut files);
        }
    }
    files.sort();
    assert!(files.len() > 10, "found only {} source files", files.len());
    let mut lines = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let product = text.split("#[cfg(test)]").next().unwrap_or("");
        for (i, line) in product.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") {
                continue;
            }
            lines.push((file.clone(), i + 1, line.to_owned()));
        }
    }
    lines
}

/// `line` names the standard library's `std::fs` (not `cap_std::fs`).
fn mentions_std_fs(line: &str) -> bool {
    line.match_indices("std::fs").any(|(i, _)| {
        !line[..i]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

fn report(what: &str, hits: &[String]) {
    assert!(hits.is_empty(), "{what}:\n{}", hits.join("\n"));
}

fn hits(pred: impl Fn(&Path, &str) -> bool) -> Vec<String> {
    product_lines()
        .into_iter()
        .filter(|(f, _, l)| pred(f, l))
        .map(|(f, n, l)| format!("  {}:{n}: {}", f.display(), l.trim()))
        .collect()
}

#[test]
fn std_fs_needs_a_reason() {
    report(
        "std::fs without an `// allow-std-fs: <reason>` comment (write through bomscan_core::capfs)",
        &hits(|_, l| {
            mentions_std_fs(l) && !l.contains("// allow-std-fs:")
        }),
    );
}

#[test]
fn no_ambient_writes() {
    const WRITES: [&str; 12] = [
        "fs::write(",
        "fs::copy(",
        "fs::rename(",
        "fs::create_dir(",
        "fs::create_dir_all(",
        "fs::remove_file(",
        "fs::remove_dir(",
        "fs::remove_dir_all(",
        "fs::hard_link(",
        "fs::set_permissions(",
        "File::create(",
        "fs::OpenOptions",
    ];
    report(
        "ambient filesystem write (use bomscan_core::capfs)",
        &hits(|_, l| {
            WRITES.iter().any(|w| l.contains(w))
                && !l.contains("cap_std::fs::OpenOptions")
                && !l.contains("// allow-std-fs:")
        }),
    );
}

#[test]
fn ambient_authority_only_in_capfs() {
    report(
        "ambient_authority outside bomscan-core/src/capfs.rs",
        &hits(|f, l| l.contains("ambient_authority") && !f.ends_with("bomscan-core/src/capfs.rs")),
    );
}

#[test]
fn no_tempfile_or_walkdir_in_product_code() {
    report(
        "tempfile:: or walkdir:: in product code (use cap-tempfile, Dir::entries)",
        &hits(|_, l| {
            l.contains("tempfile::") && !l.contains("cap_tempfile::") || l.contains("walkdir::")
        }),
    );
}

#[test]
fn std_fs_matcher() {
    assert!(mentions_std_fs("use std::fs;"));
    assert!(mentions_std_fs("let m = std::fs::metadata(p);"));
    assert!(mentions_std_fs("(std::fs::read(p))"));
    assert!(!mentions_std_fs("use cap_std::fs::Dir;"));
    assert!(!mentions_std_fs("use mystd::fs;"));
}

#[test]
fn the_gate_sees_capfs() {
    // Guard against a gate that silently scans nothing.
    assert!(product_lines()
        .iter()
        .any(|(f, _, l)| f.ends_with("capfs.rs") && l.contains("ambient_authority")));
}
