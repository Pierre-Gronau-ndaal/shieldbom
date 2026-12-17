//! Capability-based file writes with [`cap_std`].
//!
//! Every file bomscan writes goes through a [`Dir`] capability: `init`, the
//! SVG badge, `db export`, `db import` and the `~/.bomscan` directory. A `Dir`
//! can reach only what lies below it, so a `..` component, an absolute path or
//! a symlink that points outside the directory is refused instead of followed.
//!
//! Ambient authority (the process's right to open any path) is used in exactly
//! one place, [`open_ambient_dir`]. That function is the trust boundary: the
//! directory the user named on the command line, the current directory for
//! `init`, or `$HOME` for the database cache. Everything below it takes a
//! `&Dir`.
//!
//! SQLite still opens `vuln.db` by path, because rusqlite cannot take a `Dir`.
//! Reading the SBOM given on the command line is an ambient read of a path the
//! user chose and is not routed through here.

use std::ffi::OsStr;
use std::io::{self, Read, Write};
use std::path::{Component, Path};

pub use cap_std::fs::Dir;
use cap_std::fs::OpenOptions;

/// How [`write_from`] treats a file that already exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteMode {
    /// Fail with [`io::ErrorKind::AlreadyExists`]; the existing file is not
    /// touched. The check and the create are one system call, so there is no
    /// window between them.
    CreateNew,
    /// Create the file, or truncate and overwrite it.
    Replace,
}

/// The trust boundary: open `path` with the process's ambient authority.
///
/// This is the only function in bomscan that calls
/// [`cap_std::ambient_authority`]. Call it once, with a directory the user
/// named or one bomscan owns, and pass the returned [`Dir`] down.
///
/// # Errors
///
/// Any error from opening the directory.
pub fn open_ambient_dir(path: &Path) -> io::Result<Dir> {
    Dir::open_ambient_dir(path, cap_std::ambient_authority())
}

/// Split an output path from the command line into its parent directory and
/// its file name, without touching the filesystem.
///
/// The parent of a bare file name is `.`. The file name is always a single
/// normal component: no separator, never `.` or `..`.
///
/// # Errors
///
/// [`io::ErrorKind::InvalidInput`] when the path does not end in a file name:
/// it is empty, a root, or ends in `.` or `..`.
pub fn split_output_path(path: &Path) -> io::Result<(&Path, &OsStr)> {
    let not_a_file = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{} does not name a file", path.display()),
        )
    };
    // `Path::components` drops a trailing `.` and a trailing separator, so
    // `out/.` and `out/badge.svg/` would look like `out` and `out/badge.svg`.
    // Refuse both on the raw text before normalising: neither names a file.
    let raw = path.as_os_str().as_encoded_bytes();
    let is_sep = |b: &u8| b.is_ascii() && std::path::is_separator(char::from(*b));
    match raw {
        [.., last] if is_sep(last) => return Err(not_a_file()),
        [.., sep, b'.'] if is_sep(sep) => return Err(not_a_file()),
        _ => {}
    }
    let name = match path.components().next_back() {
        Some(Component::Normal(name)) => name,
        _ => return Err(not_a_file()),
    };
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    Ok((parent, name))
}

/// Open the parent directory of `path` as a capability and return it with the
/// file name, for writing a file the user named on the command line.
///
/// # Errors
///
/// The errors of [`split_output_path`] and [`open_ambient_dir`].
pub fn open_parent(path: &Path) -> io::Result<(Dir, &OsStr)> {
    let (parent, name) = split_output_path(path)?;
    Ok((open_ambient_dir(parent)?, name))
}

/// Write everything `src` yields to `name` inside `dir`.
///
/// `name` is resolved inside `dir` only: `..`, an absolute path or a symlink
/// that leads outside `dir` fails. Returns the number of bytes written.
///
/// # Errors
///
/// [`io::ErrorKind::AlreadyExists`] for [`WriteMode::CreateNew`] when `name`
/// exists, and any error from opening, copying or syncing.
pub fn write_from(
    dir: &Dir,
    name: impl AsRef<Path>,
    src: &mut dyn Read,
    mode: WriteMode,
) -> io::Result<u64> {
    let mut options = OpenOptions::new();
    options.write(true);
    match mode {
        WriteMode::CreateNew => options.create_new(true),
        WriteMode::Replace => options.create(true).truncate(true),
    };
    let mut file = dir.open_with(name.as_ref(), &options)?;
    let written = io::copy(src, &mut file)?;
    file.flush()?;
    file.sync_all()?;
    Ok(written)
}

/// Write `bytes` to `name` inside `dir`; see [`write_from`].
///
/// # Errors
///
/// The errors of [`write_from`].
pub fn write_bytes(
    dir: &Dir,
    name: impl AsRef<Path>,
    bytes: &[u8],
    mode: WriteMode,
) -> io::Result<()> {
    write_from(dir, name, &mut &*bytes, mode).map(|_| ())
}

/// Replace `name` inside `dir` with the content of `src`, atomically.
///
/// The data goes to a [`cap_tempfile::TempFile`] in the same directory first
/// (an unnamed `O_TMPFILE` on Linux, a randomly named file elsewhere), which is
/// synced and then renamed over `name`. A reader of `name` sees either the old
/// file or the complete new one, never a partial copy. On any error the
/// temporary file is removed when it is dropped, and `name` is left as it was.
/// The new file gets the usual mode (`0o666` minus the umask), so it stays
/// writable for its owner.
///
/// # Errors
///
/// Any error from creating or writing the temporary file or from the rename;
/// `name` that leads out of `dir` fails at the rename.
pub fn replace_atomically(dir: &Dir, name: &OsStr, src: &mut dyn Read) -> io::Result<u64> {
    let mut tmp = cap_tempfile::TempFile::new(dir)?;
    let written = io::copy(src, &mut tmp)?;
    tmp.flush()?;
    tmp.as_file().sync_all()?;
    tmp.replace(name)?;
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn sandbox() -> (tempfile::TempDir, Dir) {
        let tmp = tempfile::tempdir().unwrap();
        // Work one level down, so an escape to `..` lands in a directory the
        // test can inspect.
        std::fs::create_dir(tmp.path().join("inner")).unwrap();
        let dir = open_ambient_dir(&tmp.path().join("inner")).unwrap();
        (tmp, dir)
    }

    fn outer_entries(tmp: &tempfile::TempDir) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(tmp.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    // --- split_output_path -------------------------------------------------

    #[test]
    fn split_accepts_file_names() {
        for (input, parent, name) in [
            ("badge.svg", ".", "badge.svg"),
            ("./badge.svg", ".", "badge.svg"),
            ("out/badge.svg", "out", "badge.svg"),
            ("../badge.svg", "..", "badge.svg"),
            ("/tmp/x/badge.svg", "/tmp/x", "badge.svg"),
            ("out/x.", "out", "x."),
            ("report.", ".", "report."),
            ("out/.x", "out", ".x"),
        ] {
            let (p, n) = split_output_path(Path::new(input)).unwrap();
            assert_eq!((p, n), (Path::new(parent), OsStr::new(name)), "{input}");
        }
    }

    #[test]
    fn split_refuses_paths_without_a_file_name() {
        for input in [
            "",
            ".",
            "..",
            "/",
            "out/.",
            "out/..",
            "a/b/..",
            "./.",
            "out/badge.svg/",
            "out//",
        ] {
            let err = split_output_path(Path::new(input)).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "{input:?}");
            assert!(
                err.to_string().contains("does not name a file"),
                "{input:?}"
            );
        }
    }

    // --- write_bytes / write_from: happy paths -----------------------------

    #[test]
    fn create_new_writes_and_round_trips() {
        let (_tmp, dir) = sandbox();
        write_bytes(&dir, "a.txt", b"hello", WriteMode::CreateNew).unwrap();
        assert_eq!(dir.read_to_string("a.txt").unwrap(), "hello");
    }

    #[test]
    fn write_from_reports_the_byte_count() {
        let (_tmp, dir) = sandbox();
        let n = write_from(&dir, "a", &mut &b"12345"[..], WriteMode::Replace).unwrap();
        assert_eq!(n, 5);
    }

    #[test]
    fn empty_content_creates_an_empty_file() {
        let (_tmp, dir) = sandbox();
        write_bytes(&dir, "empty", b"", WriteMode::CreateNew).unwrap();
        assert_eq!(dir.metadata("empty").unwrap().len(), 0);
    }

    #[test]
    fn writes_into_a_subdirectory_of_the_capability() {
        let (_tmp, dir) = sandbox();
        dir.create_dir_all("a/b").unwrap();
        write_bytes(&dir, "a/b/c.txt", b"x", WriteMode::CreateNew).unwrap();
        assert_eq!(dir.read_to_string("a/b/c.txt").unwrap(), "x");
    }

    #[test]
    fn replace_truncates_longer_old_content() {
        let (_tmp, dir) = sandbox();
        write_bytes(&dir, "f", b"a much longer old body", WriteMode::Replace).unwrap();
        write_bytes(&dir, "f", b"new", WriteMode::Replace).unwrap();
        assert_eq!(dir.read_to_string("f").unwrap(), "new");
    }

    // --- error variants ----------------------------------------------------

    #[test]
    fn create_new_on_existing_name_fails_and_keeps_the_original() {
        let (_tmp, dir) = sandbox();
        write_bytes(&dir, "f", b"original", WriteMode::CreateNew).unwrap();
        let err = write_bytes(&dir, "f", b"intruder", WriteMode::CreateNew).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(dir.read_to_string("f").unwrap(), "original");
    }

    #[test]
    fn missing_subdirectory_fails() {
        let (_tmp, dir) = sandbox();
        let err = write_bytes(&dir, "nope/f", b"x", WriteMode::Replace).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn open_ambient_dir_on_a_missing_directory_fails() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(open_ambient_dir(&tmp.path().join("missing")).is_err());
    }

    #[test]
    fn open_parent_on_a_missing_parent_fails_without_creating_it() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("missing").join("badge.svg");
        assert!(open_parent(&path).is_err());
        assert!(!tmp.path().join("missing").exists());
    }

    #[test]
    fn open_parent_writes_where_the_user_pointed() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("badge.svg");
        let (dir, name) = open_parent(&path).unwrap();
        write_bytes(&dir, name, b"<svg/>", WriteMode::Replace).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "<svg/>");
    }

    // --- upstream escape cases, re-pointed at bomscan's writer -------------
    // (cap-std 4.0.3 tests/fs.rs and tests/symlinks.rs: `..`, absolute paths,
    // absolute and relative symlinks that leave the directory.)

    #[test]
    fn dot_dot_escape_is_refused() {
        let (tmp, dir) = sandbox();
        let before = outer_entries(&tmp);
        for name in ["../escape", "a/../../escape", "./../escape"] {
            assert!(
                write_bytes(&dir, name, b"x", WriteMode::Replace).is_err(),
                "{name}"
            );
        }
        assert_eq!(outer_entries(&tmp), before);
    }

    #[test]
    fn absolute_path_is_refused() {
        let (tmp, dir) = sandbox();
        let target = tmp.path().join("abs.txt");
        assert!(write_bytes(&dir, &target, b"x", WriteMode::Replace).is_err());
        assert!(!target.exists());
    }

    #[cfg(unix)]
    #[test]
    fn absolute_symlink_out_of_the_directory_is_not_followed() {
        let (tmp, dir) = sandbox();
        let victim = tmp.path().join("victim");
        std::fs::write(&victim, b"keep").unwrap();
        std::os::unix::fs::symlink(&victim, tmp.path().join("inner/link")).unwrap();
        for mode in [WriteMode::Replace, WriteMode::CreateNew] {
            assert!(write_bytes(&dir, "link", b"pwned", mode).is_err());
        }
        assert_eq!(std::fs::read(&victim).unwrap(), b"keep");
    }

    #[cfg(unix)]
    #[test]
    fn relative_symlink_out_of_the_directory_is_not_followed() {
        let (tmp, dir) = sandbox();
        let victim = tmp.path().join("victim");
        std::fs::write(&victim, b"keep").unwrap();
        std::os::unix::fs::symlink("../victim", tmp.path().join("inner/link")).unwrap();
        assert!(write_bytes(&dir, "link", b"pwned", WriteMode::Replace).is_err());
        assert_eq!(std::fs::read(&victim).unwrap(), b"keep");
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_subdirectory_out_of_the_directory_is_not_followed() {
        let (tmp, dir) = sandbox();
        std::fs::create_dir(tmp.path().join("elsewhere")).unwrap();
        std::os::unix::fs::symlink(tmp.path().join("elsewhere"), tmp.path().join("inner/sub"))
            .unwrap();
        assert!(write_bytes(&dir, "sub/f", b"x", WriteMode::Replace).is_err());
        assert!(dir.create_dir_all("sub/deeper").is_err());
        assert!(!tmp.path().join("elsewhere/f").exists());
        assert!(!tmp.path().join("elsewhere/deeper").exists());
    }

    #[cfg(unix)]
    #[test]
    fn symlink_inside_the_directory_is_followed() {
        let (_tmp, dir) = sandbox();
        write_bytes(&dir, "real", b"old", WriteMode::CreateNew).unwrap();
        dir.symlink("real", "alias").unwrap();
        write_bytes(&dir, "alias", b"new", WriteMode::Replace).unwrap();
        assert_eq!(dir.read_to_string("real").unwrap(), "new");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn proc_self_mem_is_unreachable_through_the_directory() {
        let (_tmp, dir) = sandbox();
        assert!(write_bytes(&dir, "/proc/self/mem", b"x", WriteMode::Replace).is_err());
    }

    // --- replace_atomically ------------------------------------------------

    fn names(dir: &Dir) -> Vec<String> {
        let mut v: Vec<String> = dir
            .entries()
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn replace_atomically_creates_and_replaces() {
        let (_tmp, dir) = sandbox();
        let name = OsStr::new("vuln.db");
        assert_eq!(replace_atomically(&dir, name, &mut &b"one"[..]).unwrap(), 3);
        replace_atomically(&dir, name, &mut &b"second"[..]).unwrap();
        assert_eq!(dir.read_to_string("vuln.db").unwrap(), "second");
        assert_eq!(names(&dir), ["vuln.db"], "no temporary file is left");
    }

    struct FailingReader;
    impl Read for FailingReader {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("source went away"))
        }
    }

    #[test]
    fn replace_atomically_keeps_the_original_when_the_source_fails() {
        let (_tmp, dir) = sandbox();
        write_bytes(&dir, "vuln.db", b"good", WriteMode::CreateNew).unwrap();
        let err = replace_atomically(&dir, OsStr::new("vuln.db"), &mut FailingReader).unwrap_err();
        assert_eq!(err.to_string(), "source went away");
        assert_eq!(dir.read_to_string("vuln.db").unwrap(), "good");
        assert_eq!(names(&dir), ["vuln.db"], "the temporary file is removed");
    }

    #[cfg(unix)]
    #[test]
    fn replace_atomically_leaves_the_file_writable_for_its_owner() {
        // `db update` writes vuln.db after a `db import`, so the replaced file
        // must not be read-only (cap-tempfile's doc comment says "read-only";
        // the code uses 0o666 minus the umask, and this pins that).
        use cap_std::fs::PermissionsExt;
        let (_tmp, dir) = sandbox();
        replace_atomically(&dir, OsStr::new("vuln.db"), &mut &b"x"[..]).unwrap();
        let mode = dir.metadata("vuln.db").unwrap().permissions().mode();
        assert_ne!(mode & 0o200, 0, "mode {mode:o}");
    }

    #[test]
    fn replace_atomically_refuses_an_escaping_name() {
        let (tmp, dir) = sandbox();
        let before = outer_entries(&tmp);
        assert!(replace_atomically(&dir, OsStr::new("../vuln.db"), &mut &b"x"[..]).is_err());
        assert_eq!(outer_entries(&tmp), before);
        assert!(names(&dir).is_empty());
    }

    // --- properties --------------------------------------------------------

    fn component() -> impl Strategy<Value = &'static str> {
        prop_oneof![Just(".."), Just("."), Just("a"), Just("b"), Just("")]
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(128))]

        /// Whatever relative name is given, a write never creates or changes
        /// anything outside the capability.
        #[test]
        fn no_write_escapes_the_directory(parts in prop::collection::vec(component(), 1..6)) {
            let (tmp, dir) = sandbox();
            dir.create_dir_all("a/b").unwrap();
            let before = outer_entries(&tmp);
            let name = parts.join("/");
            let _ = write_bytes(&dir, &name, b"x", WriteMode::Replace);
            prop_assert_eq!(outer_entries(&tmp), before);
        }

        /// A split path's name is one normal component, and parent + name
        /// gives back the same path.
        #[test]
        fn split_name_is_one_normal_component(
            parts in prop::collection::vec(prop_oneof![Just(".."), Just("."), Just("a"), Just("b.svg")], 1..6),
            absolute in any::<bool>(),
        ) {
            let text = format!("{}{}", if absolute { "/" } else { "" }, parts.join("/"));
            let path = Path::new(&text);
            if let Ok((parent, name)) = split_output_path(path) {
                prop_assert!(name != "." && name != "..");
                prop_assert!(!name.as_encoded_bytes().contains(&b'/'));
                let no_cur = |p: &Path| -> Vec<std::path::PathBuf> {
                    p.components()
                        .filter(|c| *c != Component::CurDir)
                        .map(|c| c.as_os_str().into())
                        .collect()
                };
                prop_assert_eq!(no_cur(&parent.join(name)), no_cur(path));
            }
        }
    }
}
