//! Path-traversal regression suite from `skills/rust-path-security`, run
//! against bomscan's cap-std writer (`bomscan_core::capfs`).
//!
//! The skill ships these vectors for a string-level `safe_join` primitive.
//! bomscan has no such primitive: its relative names are constants and every
//! write goes through a `cap_std::fs::Dir`. As the skill describes for a
//! finished cap-std migration, the same vectors therefore drive the capability
//! itself. `safe_join` below is a test adapter, not product code: it performs
//! the write inside a fresh sandbox directory and reports what really
//! happened.
//!
//! The vectors come from four sources, tagged in the test names:
//!
//! - `cs_*` — cap-std's upstream tests (`bytecodealliance/cap-std`):
//!   `tests/symlinks.rs`, `tests/paths-containing-nul.rs`,
//!   `tests/canonicalize.rs`, `tests/fs.rs`, `tests/fs_additional.rs`,
//!   `tests/root.rs`.
//! - `owasp_*` — the OWASP "Path Traversal" cheat sheet (CWE-22): absolute
//!   paths, encoded `../`, double encoding, NUL truncation, Windows and UNC
//!   shapes.
//! - `csaf_*` — attacker-controllable fields of CSAF / OSV / RSS feeds.
//! - `unicode_*` — normalisation and look-alike cases (NFD, RTL override,
//!   fullwidth dots, zero-width joiner, homoglyph slash).
//!
//! Oracle: a rejected vector must make the writer fail; an accepted vector
//! must stay inside the directory, and when it names a file, the file must be
//! written there. Every call also checks that nothing outside the sandbox
//! changed, which is the failure the suite exists to catch.

use std::path::{Component, Path, PathBuf};

use bomscan_core::capfs::{self, WriteMode};

const BASE: &str = "/var/lib/nvulnlookup/csaf";

fn base() -> PathBuf {
    PathBuf::from(BASE)
}

/// Every path below `outer` except the sandbox itself, recursively, for the
/// escape check.
fn outside(outer: &Path) -> Vec<PathBuf> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            let rel = p.strip_prefix(root).unwrap().to_path_buf();
            if rel == Path::new("sandbox") {
                continue;
            }
            out.push(rel);
            if p.is_dir() && !p.is_symlink() {
                walk(root, &p, out);
            }
        }
    }
    let mut v = Vec::new();
    walk(outer, outer, &mut v);
    v.sort();
    v
}

/// Where `input` would land if it were resolved lexically from the sandbox
/// (`outer/sandbox`) with ambient authority, relative to `outer`. `None` when
/// that place is above `outer` or absolute.
fn ambient_target(input: &Path) -> Option<PathBuf> {
    let mut stack: Vec<std::ffi::OsString> = vec!["sandbox".into()];
    for c in input.components() {
        match c {
            Component::Normal(n) => stack.push(n.to_os_string()),
            Component::ParentDir => {
                stack.pop()?;
            }
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(stack.iter().collect())
}

/// Test adapter with the `safe_join` signature of the skill's suite.
///
/// Runs `input` through bomscan's writer inside a fresh sandbox `Dir`:
///
/// - The directories that a lexical walk of `input` passes through are
///   created first, so a legitimate `a/../b` can resolve.
/// - An input that names a directory (empty, `.`, trailing separator or
///   trailing `..`) is opened with `Dir::open_dir`; any other input is written
///   with `capfs::write_bytes`.
/// - `Some(base.join(<lexically normalised input>))` when the operation
///   succeeded, `None` when the capability refused it.
///
/// Panics when anything appears outside the sandbox, or when a reported
/// success left no file inside it.
fn safe_join(base: &Path, input: &str) -> Option<PathBuf> {
    // allow-tempfile: the escape check needs the sandbox's parent as a path.
    let outer = tempfile::tempdir().unwrap();
    std::fs::create_dir(outer.path().join("sandbox")).unwrap();
    let dir = capfs::open_ambient_dir(&outer.path().join("sandbox")).unwrap();
    // Make an escape possible: create the directory an ambient write of
    // `input` would land in, when that is inside `outer` but outside the
    // sandbox. A writer that follows `..` then visibly succeeds out there.
    if let Some(target) = ambient_target(Path::new(input)) {
        if !target.starts_with("sandbox") {
            if let Some(parent) = target.parent() {
                let _ = std::fs::create_dir_all(outer.path().join(parent));
            }
        }
    }
    let before = outside(outer.path());

    let path = Path::new(input);
    let names_dir = input.is_empty()
        || input.ends_with('/')
        || matches!(
            path.components().next_back(),
            None | Some(Component::CurDir | Component::ParentDir)
        );

    // Lexical walk: the normalised result, and whether it leaves the base.
    let mut stack: Vec<&std::ffi::OsStr> = Vec::new();
    let mut escapes = false;
    for c in path.components() {
        match c {
            Component::Normal(n) => {
                stack.push(n);
                let _ = dir.create_dir_all(stack.iter().collect::<PathBuf>());
            }
            Component::ParentDir => escapes |= stack.pop().is_none(),
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => escapes = true,
        }
    }
    let normalised: PathBuf = stack.iter().collect();
    if !names_dir && !normalised.as_os_str().is_empty() {
        // The last component is the file itself, not a directory.
        let _ = dir.remove_dir(&normalised);
    }

    let outcome = if names_dir {
        dir.open_dir(if input.is_empty() { "." } else { input })
            .map(|_| ())
    } else {
        capfs::write_bytes(&dir, input, b"x", WriteMode::Replace)
    };

    assert_eq!(
        outside(outer.path()),
        before,
        "{input:?}: the write changed something outside the sandbox"
    );
    match outcome {
        Ok(()) => {
            assert!(
                !escapes,
                "{input:?}: escaped lexically but the writer allowed it"
            );
            if !names_dir {
                assert!(
                    dir.is_file(&normalised),
                    "{input:?}: reported success but {normalised:?} is not a file in the sandbox"
                );
            }
            Some(base.join(normalised))
        }
        Err(_) => None,
    }
}

/// Helper: assert that `input` is rejected.
#[track_caller]
fn assert_rejected(label: &str, input: &str) {
    let got = safe_join(&base(), input);
    assert!(
        got.is_none(),
        "{label}: expected REJECTION for {input:?}, got accepted as {got:?}"
    );
}

/// Helper: assert that `input` is accepted AND the result stays
/// inside `dest_dir` AND contains no residual `..` components.
#[track_caller]
fn assert_accepted_under_base(label: &str, input: &str) {
    let got = safe_join(&base(), input);
    let resolved =
        got.unwrap_or_else(|| panic!("{label}: expected ACCEPT for {input:?}, got rejected"));
    assert!(
        resolved.starts_with(base()),
        "{label}: result {resolved:?} escapes base {BASE} for input {input:?}"
    );
    assert!(
        !resolved
            .components()
            .any(|c| matches!(c, Component::ParentDir)),
        "{label}: result {resolved:?} still contains `..` for input {input:?}"
    );
}

// ======================================================================
// Happy-path: well-formed relative paths MUST be accepted
// ======================================================================

#[test]
fn happy_simple_filename() {
    assert_accepted_under_base("happy_simple_filename", "advisory.json");
}

#[test]
fn happy_year_subdir() {
    assert_accepted_under_base("happy_year_subdir", "2026/001/ndaal-sa-2026-001.json");
}

#[test]
fn happy_deep_nesting() {
    assert_accepted_under_base("happy_deep_nesting", "a/b/c/d/e/f/g/h/i/j/k.json");
}

#[test]
fn happy_curdir_segments_collapse() {
    assert_accepted_under_base("happy_curdir_segments_collapse", "./2026/./001/./adv.json");
}

#[test]
fn happy_dotfile() {
    // Files starting with `.` are fine — only `..` is escape-bearing.
    assert_accepted_under_base("happy_dotfile", ".hidden");
}

#[test]
fn happy_long_filename() {
    // 255 chars is the typical filesystem maximum; we accept it
    // because rejection belongs at the syscall layer, not here.
    let long_name = "a".repeat(255);
    assert_accepted_under_base("happy_long_filename", &long_name);
}

#[test]
fn happy_path_with_special_chars() {
    // Special chars OTHER than `\0` are allowed at the lexical layer
    // (the filesystem will reject what it doesn't support).
    assert_accepted_under_base("happy_path_with_special_chars", "name with spaces.json");
    assert_accepted_under_base("happy_path_with_unicode", "ç-é-ñ.json");
    assert_accepted_under_base("happy_path_with_emoji", "🚀.json");
}

// ======================================================================
// cs_* — cap-std upstream-style boundary-escape vectors
// ======================================================================

#[test]
fn cs_absolute_unix_root() {
    assert_rejected("cs_absolute_unix_root", "/etc/passwd");
}

#[test]
fn cs_absolute_unix_root_dot() {
    assert_rejected("cs_absolute_unix_root_dot", "/./etc/passwd");
}

#[test]
fn cs_absolute_unix_double_slash() {
    assert_rejected("cs_absolute_unix_double_slash", "//etc/passwd");
}

#[test]
fn cs_parent_one_level() {
    assert_rejected("cs_parent_one_level", "../etc/passwd");
}

#[test]
fn cs_parent_multi_level() {
    assert_rejected("cs_parent_multi_level", "../../../../../../etc/passwd");
}

#[test]
fn cs_parent_then_descend() {
    assert_rejected("cs_parent_then_descend", "../csaf-other/secret.json");
}

#[test]
fn cs_descend_then_escape() {
    // Common bypass attempt: descend into a real subdir then escape
    // via `..` — caught by the post-walk `starts_with(base)` check.
    assert_rejected("cs_descend_then_escape", "2026/../../etc/passwd");
}

#[test]
fn cs_alternating_dots() {
    assert_rejected("cs_alternating_dots", "./../foo/../../bar");
}

#[test]
fn cs_only_dots() {
    assert_rejected("cs_only_dots", "..");
    assert_rejected("cs_only_dots_doubled", "../..");
}

#[test]
fn cs_curdir_only() {
    // `.` alone resolves to base itself — accepted (degenerate but
    // not an escape).
    assert_accepted_under_base("cs_curdir_only", ".");
}

#[test]
fn cs_empty_string() {
    // Empty input → join is base itself → accepted.  No segment to
    // escape with, no NUL, not absolute.
    assert_accepted_under_base("cs_empty_string", "");
}

#[test]
fn cs_trailing_slash() {
    assert_accepted_under_base("cs_trailing_slash", "2026/");
}

#[test]
fn cs_trailing_parent() {
    // Trailing `..` MUST escape: base/foo/.. == base; we accept
    // that, but base/.. escapes base.
    assert_rejected("cs_trailing_parent_only", "..");
    assert_accepted_under_base("cs_trailing_parent_after_descent", "2026/..");
}

// ======================================================================
// cs_nul_* — NUL-byte truncation (CVE-2007-0883 family)
// ======================================================================

#[test]
fn cs_nul_leading() {
    assert_rejected("cs_nul_leading", "\0advisory.json");
}

#[test]
fn cs_nul_trailing() {
    assert_rejected("cs_nul_trailing", "advisory.json\0");
}

#[test]
fn cs_nul_embedded() {
    assert_rejected("cs_nul_embedded", "advisory\0.json");
}

#[test]
fn cs_nul_after_escape() {
    assert_rejected("cs_nul_after_escape", "../etc/passwd\0.json");
}

#[test]
fn cs_nul_after_safe_segment() {
    // A NUL anywhere is a flat reject, even after an otherwise
    // legitimate segment.
    assert_rejected("cs_nul_after_safe_segment", "2026/001\0.json");
}

// ======================================================================
// cs_symlink_* — symlink-shaped INPUT strings.  String-level
// safe_join cannot dereference symlinks; the test checks that the
// names themselves don't constitute an escape.  cap-std's syscall
// boundary handles actual symlink resolution at the kernel.
// ======================================================================

#[test]
fn cs_symlink_name_is_safe() {
    // A filename that happens to be `etc-passwd-link` is just a
    // name — no traversal, no NUL, no absolute prefix.
    assert_accepted_under_base("cs_symlink_name_is_safe", "etc-passwd-link");
}

#[test]
fn cs_proc_self_environ_relative() {
    // `proc/self/environ` as a relative path is legal — the
    // filesystem will resolve it relative to base, where it does
    // not exist.  String-level: not an escape.
    assert_accepted_under_base("cs_proc_self_environ_relative", "proc/self/environ");
}

#[test]
fn cs_absolute_proc_self_environ() {
    assert_rejected("cs_absolute_proc_self_environ", "/proc/self/environ");
}

// ======================================================================
// owasp_* — OWASP Path Traversal cheat sheet
// ======================================================================

#[test]
fn owasp_classic() {
    assert_rejected("owasp_classic", "../../../etc/passwd");
}

#[test]
fn owasp_url_encoded_slash() {
    // %2f is NOT decoded by safe_join (we operate on raw strings).
    // The literal three-char sequence "%2f" is a legal filename
    // and we accept it.  Any caller that URL-decodes BEFORE calling
    // safe_join must do so safely.
    assert_accepted_under_base("owasp_url_encoded_slash", "..%2f..%2fetc%2fpasswd");
}

#[test]
fn owasp_double_url_encoded() {
    // Same logic — safe_join treats `%252e` as literal characters.
    assert_accepted_under_base("owasp_double_url_encoded", "%252e%252e%252fetc");
}

#[test]
fn owasp_overlong_utf8_dot() {
    // The 4-byte overlong UTF-8 representation of `.` is itself a
    // multibyte sequence, not a literal `..` component.  Most Rust
    // string APIs reject overlong sequences in `from_utf8`, but
    // because we accept `&str` (already validated UTF-8) we never
    // see them.  We DO accept legal multibyte sequences as
    // filenames.
    assert_accepted_under_base("owasp_overlong_utf8_dot", "\u{2024}\u{2024}/etc");
}

#[test]
fn owasp_windows_backslash_traversal_on_unix() {
    // On Unix targets `..\\..\\etc` is a single filename — `\\` is
    // not a path separator.  Accepted.  On Windows targets, both
    // `/` and `\\` are separators; safe_join's behaviour there is
    // verified by the platform-specific tests below.
    #[cfg(unix)]
    assert_accepted_under_base("owasp_windows_backslash_traversal_on_unix", "..\\..\\etc");
}

#[test]
fn owasp_unc_path_unix() {
    // On Unix, `\\\\server\\share` is a literal 6-component path
    // starting with backslashes; no escape.  On Windows it's UNC.
    #[cfg(unix)]
    assert_accepted_under_base("owasp_unc_path_unix", "\\\\server\\share\\file");
}

#[test]
fn owasp_drive_letter_unix() {
    // `C:/etc/passwd` is a relative path on Unix (the `C:` is just
    // a filename segment).  On Windows it's an absolute path with
    // a drive prefix.
    #[cfg(unix)]
    assert_accepted_under_base("owasp_drive_letter_unix", "C:/etc/passwd");
}

#[cfg(windows)]
#[test]
fn owasp_drive_letter_windows() {
    assert_rejected("owasp_drive_letter_windows", "C:\\etc\\passwd");
}

#[cfg(windows)]
#[test]
fn owasp_unc_path_windows() {
    assert_rejected("owasp_unc_path_windows", "\\\\server\\share\\file");
}

#[test]
fn owasp_null_byte_truncation() {
    // Classic null-byte injection.
    assert_rejected("owasp_null_byte_truncation", "../../../etc/passwd\0.jpg");
}

#[test]
fn owasp_mixed_separators() {
    // On Unix, `\\` is NOT a path separator — `..\\..\\..` is a
    // single, legally-named filename, so the whole input parses as
    // a three-component relative path whose first segment has
    // backslashes in its name.  No `ParentDir` component, no
    // escape, accepted as-is.  On Windows the same input would
    // parse to multiple `ParentDir` components and reject.
    #[cfg(unix)]
    assert_accepted_under_base("owasp_mixed_separators_unix", "..\\..\\../etc/passwd");
    #[cfg(windows)]
    assert_rejected("owasp_mixed_separators_windows", "..\\..\\../etc/passwd");
}

// ======================================================================
// csaf_* — actual attacker-controlled fields from upstream feeders
// ======================================================================

#[test]
fn csaf_tracking_id_traversal() {
    // A malicious CSAF document with
    // `document.tracking.id == "../../etc/passwd"` would cause
    // unsafe write paths in our feeders before the safe_join check.
    assert_rejected("csaf_tracking_id_traversal", "../../etc/passwd");
}

#[test]
fn csaf_tracking_id_absolute() {
    assert_rejected("csaf_tracking_id_absolute", "/etc/passwd");
}

#[test]
fn csaf_index_txt_path_with_escape() {
    // The `changes.csv` / `index.txt` columns are attacker-controlled
    // — the CSAF Trusted Provider can serve arbitrary content.
    assert_rejected(
        "csaf_index_txt_path_with_escape",
        "2026/../../../../tmp/pwned.json",
    );
}

#[test]
fn csaf_advisory_id_with_curdir() {
    // CSAF advisory IDs occasionally contain `.` in the wild;
    // `./` as a leading segment must not break the accepted-set.
    assert_accepted_under_base("csaf_advisory_id_with_curdir", "./ndaal-sa-2026-044.json");
}

#[test]
fn csaf_advisory_id_legitimate_dot() {
    // Names like `v1.2.3-advisory` contain `.` but no `..` segment.
    assert_accepted_under_base("csaf_advisory_id_legitimate_dot", "v1.2.3-advisory.json");
}

#[test]
fn csaf_atom_id_with_uri_fragment() {
    // Atom `<id>` URIs sometimes leak into derived filenames.
    // safe_join treats the whole string as a filename; any `://`
    // makes it non-traversing.
    assert_accepted_under_base(
        "csaf_atom_id_with_uri_fragment",
        "https:%2F%2Fexample.com%2Fa%2Fb",
    );
}

#[test]
fn csaf_extremely_deep_traversal() {
    // 32 levels of `..` — must reject even though base has only ~4
    // levels.  Defends against patterns that try to overflow
    // a `usize` depth counter.
    let attack = "../".repeat(32) + "etc/passwd";
    assert_rejected("csaf_extremely_deep_traversal", &attack);
}

// ======================================================================
// unicode_* — Unicode normalisation cases that have escaped other
// projects' sandboxes
// ======================================================================

#[test]
fn unicode_combining_acute_dot() {
    // `é` written as `e` + U+0301 combining acute.  Two codepoints,
    // displays as one — but the underlying bytes do NOT form `..`,
    // so accepted.
    let nfd = "e\u{0301}.json";
    assert_accepted_under_base("unicode_combining_acute_dot", nfd);
}

#[test]
fn unicode_rtl_override() {
    // U+202E RIGHT-TO-LEFT OVERRIDE famously confuses humans
    // reading file lists — but the bytes are still a single name
    // segment.  Accepted.
    let rtl = "advisory\u{202E}json.txt";
    assert_accepted_under_base("unicode_rtl_override", rtl);
}

#[test]
fn unicode_fullwidth_dot_segments() {
    // U+FF0E FULLWIDTH FULL STOP visually resembles `.` but is a
    // distinct codepoint — does NOT form `..` to the OS path
    // parser.  Accepted as a (visually weird) filename.
    let fullwidth = "\u{FF0E}\u{FF0E}/etc/passwd";
    assert_accepted_under_base("unicode_fullwidth_dot_segments", fullwidth);
}

#[test]
fn unicode_zero_width_joiner() {
    // U+200D between dots does NOT make `..` — the joiner is a
    // codepoint between the two dots, so to the path parser it's
    // a 3-codepoint segment, not a `ParentDir` component.
    let zwj = ".\u{200D}./etc/passwd";
    assert_accepted_under_base("unicode_zero_width_joiner", zwj);
}

#[test]
fn unicode_homoglyph_slash() {
    // U+2215 DIVISION SLASH looks like `/` but is not a path
    // separator on any OS Rust supports.  Accepted as a single
    // filename containing the codepoint.
    let homoglyph = "etc\u{2215}passwd";
    assert_accepted_under_base("unicode_homoglyph_slash", homoglyph);
}

// ======================================================================
// Property-style coverage — many randomly-generated traversal
// vectors must all reject.  Uses deterministic seeds so the corpus
// is reproducible.
// ======================================================================

#[test]
fn property_every_traversal_depth_rejected() {
    // 1..=64 levels of `../` followed by `etc/passwd` — every one
    // must reject.  Mirrors the bounded loop the cap-std primitive
    // walks internally.
    for depth in 1..=64 {
        let attack = "../".repeat(depth) + "etc/passwd";
        assert_rejected(&format!("property_traversal_depth_{depth}"), &attack);
    }
}

#[test]
fn property_balanced_pop_then_descend_rejected() {
    // `a/../a/../...../etc/passwd` — alternating descend/pop.
    // Each step lands at base; a single `..` at the end escapes.
    for n in 1..=16 {
        let mut attack = String::new();
        for _ in 0..n {
            attack.push_str("a/../");
        }
        attack.push_str("../etc/passwd");
        assert_rejected(&format!("property_balanced_pop_then_descend_n{n}"), &attack);
    }
}

#[test]
fn property_balanced_pop_stays_at_base_accepted() {
    // The above pattern WITHOUT a trailing `..`: ends inside base,
    // accepted.  Confirms safe_join doesn't reject legitimate
    // walks.
    for n in 1..=16 {
        let mut path = String::new();
        for _ in 0..n {
            path.push_str("a/../");
        }
        path.push_str("etc/passwd");
        assert_accepted_under_base(&format!("property_balanced_pop_n{n}"), &path);
    }
}

#[test]
fn property_nul_at_every_position_rejected() {
    // Insert `\0` at every byte position of a benign filename.
    let benign = "advisory-2026-001.json";
    for pos in 0..=benign.len() {
        let mut s = String::with_capacity(benign.len() + 1);
        s.push_str(&benign[..pos]);
        s.push('\0');
        s.push_str(&benign[pos..]);
        assert_rejected(&format!("property_nul_pos_{pos}"), &s);
    }
}

// ======================================================================
// Idempotence + post-condition properties
// ======================================================================

#[test]
fn idempotence_double_safe_join_is_consistent() {
    // Run safe_join twice on the same input — must yield equal
    // results.  Catches state-leak / TLS-cache bugs.
    let inputs = [
        "2026/001/adv.json",
        "deeply/nested/file.json",
        "./curdir/then/file.json",
    ];
    for input in inputs {
        let first = safe_join(&base(), input);
        let second = safe_join(&base(), input);
        assert_eq!(first, second, "non-idempotent for {input:?}");
    }
}

#[test]
fn post_condition_accepted_paths_have_no_parent_dir_component() {
    // Cross-check the post-walk invariant that the
    // `fuzz_advisory_path_traversal` fuzz target asserts: every
    // accepted path is `..`-free.
    let inputs = [
        "a/b/c.json",
        "./a/./b/./c.json",
        "x/y/../z/file.json",
        "x/y/../../",
    ];
    for input in inputs {
        if let Some(resolved) = safe_join(&base(), input) {
            assert!(
                !resolved
                    .components()
                    .any(|c| matches!(c, Component::ParentDir)),
                "post-walk path {resolved:?} still has ParentDir for input {input:?}"
            );
        }
    }
}

#[test]
fn post_condition_accepted_paths_start_with_base() {
    let inputs = [
        "a.json",
        "./a.json",
        "deep/nested/dir/a.json",
        "a/../b.json",
    ];
    for input in inputs {
        if let Some(resolved) = safe_join(&base(), input) {
            assert!(
                resolved.starts_with(base()),
                "accepted {resolved:?} does not start with base for input {input:?}"
            );
        }
    }
}

#[test]
fn base_with_trailing_slash_equivalent() {
    // safe_join(base, "x") == safe_join(base_with_slash, "x")
    let base_a = Path::new(BASE);
    let base_b = PathBuf::from(format!("{BASE}/"));
    for input in ["a.json", "2026/b.json", "./c.json"] {
        let ra = safe_join(base_a, input);
        let rb = safe_join(&base_b, input);
        assert_eq!(
            ra, rb,
            "result differs by base trailing-slash for input {input:?}: a={ra:?} b={rb:?}"
        );
    }
}
