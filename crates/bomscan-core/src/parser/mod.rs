mod cyclonedx;
mod spdx;

use std::path::Path;

use anyhow::{Context, Result};

use crate::errors::BomscanError;
use crate::models::{ParsedSbom, SourceFormat};

/// Maximum allowed file size: 50 MB.
const MAX_FILE_SIZE: u64 = 50 * 1024 * 1024;

/// Maximum number of components allowed in a single SBOM.
const MAX_COMPONENT_COUNT: usize = 100_000;

/// Read all of `reader` as UTF-8, but never more than `limit` bytes: a file
/// that grew after its size was checked is rejected as too large instead of
/// being read without bound.
fn read_capped(reader: impl std::io::Read, limit: u64) -> Result<String> {
    use std::io::Read as _;
    let mut content = String::new();
    let read = reader
        .take(limit.saturating_add(1))
        .read_to_string(&mut content)?;
    let read = u64::try_from(read).unwrap_or(u64::MAX);
    if read > limit {
        return Err(BomscanError::InputTooLarge(read).into());
    }
    Ok(content)
}

/// Parse an SBOM file, auto-detecting format
pub fn parse_sbom(path: &Path) -> Result<ParsedSbom> {
    // Open once and take the size from the open handle, so the size check and
    // the read see the same file (no stat-then-open window).
    let file = std::fs::File::open(path) // allow-std-fs: the SBOM the user named on the command line
        .with_context(|| format!("Failed to read metadata: {}", path.display()))?;
    let metadata = file
        .metadata()
        .with_context(|| format!("Failed to read metadata: {}", path.display()))?;
    if metadata.len() > MAX_FILE_SIZE {
        return Err(BomscanError::InputTooLarge(metadata.len()).into());
    }

    let content = read_capped(file, MAX_FILE_SIZE)
        .with_context(|| format!("Failed to read file: {}", path.display()))?;

    let format = detect_format(path, &content)?;

    let sbom = match format {
        SourceFormat::Spdx23Json => spdx::parse_json(&content),
        SourceFormat::Spdx23TagValue => spdx::parse_tag_value(&content),
        SourceFormat::CycloneDx14Json
        | SourceFormat::CycloneDx15Json
        | SourceFormat::CycloneDx16Json
        | SourceFormat::CycloneDx17Json => cyclonedx::parse_json(&content),
        SourceFormat::CycloneDx14Xml
        | SourceFormat::CycloneDx15Xml
        | SourceFormat::CycloneDx16Xml
        | SourceFormat::CycloneDx17Xml => cyclonedx::parse_xml(&content),
        _ => Err(BomscanError::UnsupportedFormat(format.to_string()).into()),
    }?;

    // Validate component count after parsing
    if sbom.components.len() > MAX_COMPONENT_COUNT {
        return Err(BomscanError::TooManyComponents(sbom.components.len()).into());
    }

    Ok(sbom)
}

/// Sanitize a component name by removing path traversal sequences.
///
/// - Removes `../` and `..\` sequences (looped until stable to prevent bypass via `....//`)
/// - Strips leading `/` or `\`
pub fn sanitize_component_name(name: &str) -> String {
    let mut result = name.to_string();
    // Loop until no more traversal sequences remain (prevents bypass patterns like `....//`)
    loop {
        let next = result.replace("../", "").replace("..\\", "");
        if next == result {
            break;
        }
        result = next;
    }
    // Strip leading path separators
    while result.starts_with('/') || result.starts_with('\\') {
        result = result[1..].to_string();
    }
    result
}

fn detect_format(path: &Path, content: &str) -> Result<SourceFormat> {
    let filename = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

    // Try by file extension first
    if filename.ends_with(".spdx.json") {
        return Ok(SourceFormat::Spdx23Json);
    }
    if filename.ends_with(".spdx") || filename.ends_with(".spdx.tv") {
        return Ok(SourceFormat::Spdx23TagValue);
    }
    // For CycloneDX, detection only picks the JSON or XML parser. The parser
    // reads the spec version and sets the format shown in reports.
    if filename.ends_with(".cdx.json") || filename.ends_with(".bom.json") {
        return Ok(SourceFormat::CycloneDx14Json);
    }
    if filename.ends_with(".cdx.xml") || filename.ends_with(".bom.xml") {
        return Ok(SourceFormat::CycloneDx14Xml);
    }

    // Try content-based detection
    let trimmed = content.trim_start();
    if trimmed.starts_with('{') {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) {
            if value.get("spdxVersion").is_some() {
                return Ok(SourceFormat::Spdx23Json);
            }
            if value.get("bomFormat").is_some() {
                return Ok(SourceFormat::CycloneDx14Json);
            }
        }
    }

    if trimmed.starts_with("SPDXVersion:") {
        return Ok(SourceFormat::Spdx23TagValue);
    }

    if trimmed.starts_with('<') && trimmed.contains("cyclonedx") {
        return Ok(SourceFormat::CycloneDx14Xml);
    }

    Err(
        BomscanError::UnsupportedFormat(format!("Could not detect format for: {}", path.display()))
            .into(),
    )
}

/// Fuzz entry points: one body per parser, shared by every engine
/// (cargo-fuzz, honggfuzz, AFL++, test-fuzz) and by the proptest totality
/// suite (skills/rust-fuzzing, "The shared `fuzz_drive` pattern").
///
/// Each body takes untrusted bytes, never panics on them, and panics on
/// purpose when a parsed SBOM breaks an invariant, so a fuzzer reports
/// unsafe output as a crash.
#[doc(hidden)]
pub mod fuzz_drive {
    use super::{check_sanitized, cyclonedx, spdx};
    use crate::models::ParsedSbom;

    fn drive(data: &[u8], parse: fn(&str) -> anyhow::Result<ParsedSbom>) {
        let Ok(text) = std::str::from_utf8(data) else {
            return;
        };
        if let Ok(sbom) = parse(text) {
            check_sanitized(&sbom);
        }
    }

    pub fn cyclonedx_json(data: &[u8]) {
        drive(data, cyclonedx::parse_json);
    }

    pub fn cyclonedx_xml(data: &[u8]) {
        drive(data, cyclonedx::parse_xml);
    }

    pub fn spdx_json(data: &[u8]) {
        drive(data, spdx::parse_json);
    }

    pub fn spdx_tag_value(data: &[u8]) {
        drive(data, spdx::parse_tag_value);
    }

    // test-fuzz wrappers (the fourth engine): owned arguments, because
    // test-fuzz serialises them; the macro applies only under cfg(test), so
    // test-fuzz stays a dev-dependency and out of the other engines' builds.

    #[cfg_attr(test, test_fuzz::test_fuzz)]
    pub fn tf_cyclonedx_json(data: Vec<u8>) {
        cyclonedx_json(&data);
    }

    #[cfg_attr(test, test_fuzz::test_fuzz)]
    pub fn tf_cyclonedx_xml(data: Vec<u8>) {
        cyclonedx_xml(&data);
    }

    #[cfg_attr(test, test_fuzz::test_fuzz)]
    pub fn tf_spdx_json(data: Vec<u8>) {
        spdx_json(&data);
    }

    #[cfg_attr(test, test_fuzz::test_fuzz)]
    pub fn tf_spdx_tag_value(data: Vec<u8>) {
        spdx_tag_value(&data);
    }
}

/// The invariants every parsed SBOM must hold: component names are
/// sanitized (no traversal sequence, no leading separator), which
/// [`sanitize_component_name`] guarantees for every parser.
fn check_sanitized(sbom: &ParsedSbom) {
    for c in &sbom.components {
        assert!(
            !c.name.contains("../") && !c.name.contains("..\\") && !c.name.starts_with(['/', '\\']),
            "path traversal survived the parser in component name {:?}",
            c.name
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fuzz body, a parser and a test-fuzz wrapper, as table entries.
    type Drive = fn(&[u8]);
    type Parse = fn(&str) -> Result<ParsedSbom>;
    type Wrapper = fn(Vec<u8>);

    /// File -> detection -> parser -> reported format, for CycloneDX 1.6/1.7.
    #[test]
    fn parse_sbom_reports_cyclonedx_version_from_file() {
        let dir = tempfile::tempdir().unwrap();
        let cases = [
            (
                "a.cdx.json",
                r#"{"bomFormat":"CycloneDX","specVersion":"1.7","version":1,"components":[]}"#,
                SourceFormat::CycloneDx17Json,
            ),
            (
                // No CycloneDX extension: detected from the content.
                "b.json",
                r#"{"bomFormat":"CycloneDX","specVersion":"1.6","version":1,"components":[]}"#,
                SourceFormat::CycloneDx16Json,
            ),
            (
                "c.cdx.xml",
                r#"<?xml version="1.0"?><bom xmlns="http://cyclonedx.org/schema/bom/1.6" version="1"><components/></bom>"#,
                SourceFormat::CycloneDx16Xml,
            ),
            (
                "d.xml",
                r#"<?xml version="1.0"?><bom xmlns="http://cyclonedx.org/schema/bom/1.7" version="1"><components/></bom>"#,
                SourceFormat::CycloneDx17Xml,
            ),
        ];
        for (name, body, expected) in cases {
            let path = dir.path().join(name);
            std::fs::write(&path, body).unwrap();
            let sbom = parse_sbom(&path).unwrap();
            assert_eq!(sbom.format_detected, expected, "{name}");
        }
    }

    #[test]
    fn test_sanitize_component_name_removes_traversal() {
        assert_eq!(sanitize_component_name("../etc/passwd"), "etc/passwd");
        assert_eq!(
            sanitize_component_name("..\\windows\\system32"),
            "windows\\system32"
        );
        assert_eq!(sanitize_component_name("foo/../bar"), "foo/bar");
        assert_eq!(sanitize_component_name("/absolute/path"), "absolute/path");
        assert_eq!(sanitize_component_name("\\\\unc\\share"), "unc\\share");
    }

    #[test]
    fn test_sanitize_component_name_bypass_patterns() {
        // `....//` collapses to `../` after first pass — loop prevents bypass
        assert_eq!(sanitize_component_name("....//etc/passwd"), "etc/passwd");
        // `..././` similarly collapses
        assert_eq!(sanitize_component_name("..././etc/passwd"), "etc/passwd");
        // Deeply nested bypass attempt
        assert_eq!(
            sanitize_component_name("....//....//....//etc/passwd"),
            "etc/passwd"
        );
    }

    #[test]
    fn test_sanitize_component_name_preserves_normal() {
        assert_eq!(sanitize_component_name("openssl"), "openssl");
        assert_eq!(sanitize_component_name("my-package"), "my-package");
        assert_eq!(
            sanitize_component_name("org.apache.log4j"),
            "org.apache.log4j"
        );
    }

    // -- fuzz_drive: the one body every fuzz engine and the proptest suite run --

    /// Every bundled example and test fixture is a known-valid input; the
    /// fuzz bodies must take them without panicking (they seed the corpora).
    #[test]
    fn fuzz_drive_accepts_the_seed_corpus() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let seeds: [(&str, Drive); 2] = [
            (
                "examples/smart-gateway-firmware.cdx.json",
                fuzz_drive::cyclonedx_json,
            ),
            (
                "examples/smart-gateway-firmware.spdx.json",
                fuzz_drive::spdx_json,
            ),
        ];
        for (file, drive) in seeds {
            let bytes = std::fs::read(root.join(file)).unwrap();
            drive(&bytes);
        }
        fuzz_drive::cyclonedx_xml(
            br#"<?xml version="1.0"?><bom xmlns="http://cyclonedx.org/schema/bom/1.5" version="1"><components><component type="library"><name>zlib</name><version>1.3</version></component></components></bom>"#,
        );
        fuzz_drive::spdx_tag_value(
            b"SPDXVersion: SPDX-2.3\nPackageName: zlib\nPackageVersion: 1.3\n",
        );
    }

    /// Non-UTF-8 and empty input are rejected quietly, never a panic.
    #[test]
    fn fuzz_drive_tolerates_garbage() {
        for data in [&b""[..], b"\xff\xfe\x00", b"{", b"<bom", b"SPDXVersion:"] {
            fuzz_drive::cyclonedx_json(data);
            fuzz_drive::cyclonedx_xml(data);
            fuzz_drive::spdx_json(data);
            fuzz_drive::spdx_tag_value(data);
        }
    }

    /// The invariant the bodies enforce: a traversal name that survives the
    /// parser is a bug, and the body must say so loudly.
    #[test]
    #[should_panic(expected = "path traversal survived")]
    fn fuzz_drive_invariant_rejects_traversal() {
        check_sanitized(&ParsedSbom {
            format_detected: SourceFormat::CycloneDx15Json,
            components: vec![crate::models::Component {
                name: "../../etc/passwd".to_string(),
                version: String::new(),
                supplier: None,
                cpe: None,
                purl: None,
                licenses: Vec::new(),
                hashes: Vec::new(),
                source_format: SourceFormat::CycloneDx15Json,
            }],
        });
    }

    /// The committed fuzz seed corpus must be valid input: a seed the parser
    /// rejects starts the fuzzer from nothing.
    #[test]
    fn fuzz_seed_corpus_parses_to_components() {
        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/corpus");
        let parsers: [(&str, Parse); 4] = [
            ("fuzz_cyclonedx_json", cyclonedx::parse_json),
            ("fuzz_cyclonedx_xml", cyclonedx::parse_xml),
            ("fuzz_spdx_json", spdx::parse_json),
            ("fuzz_spdx_tag_value", spdx::parse_tag_value),
        ];
        for (target, parse) in parsers {
            let entries: Vec<_> = std::fs::read_dir(corpus.join(target)).unwrap().collect();
            assert!(!entries.is_empty(), "{target}: empty seed corpus");
            for entry in entries {
                let path = entry.unwrap().path();
                let text = std::fs::read_to_string(&path).unwrap();
                let sbom = parse(&text).unwrap_or_else(|e| panic!("{}: {e:#}", path.display()));
                assert!(
                    !sbom.components.is_empty(),
                    "{}: no components",
                    path.display()
                );
            }
        }
    }

    /// test-fuzz captures the arguments of these calls as its corpus
    /// (`cargo test-fuzz --target tf_<parser>` then fuzzes from them).
    #[test]
    fn test_fuzz_wrappers_take_the_seed_corpus() {
        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/corpus");
        let wrappers: [(&str, Wrapper); 4] = [
            ("fuzz_cyclonedx_json", fuzz_drive::tf_cyclonedx_json),
            ("fuzz_cyclonedx_xml", fuzz_drive::tf_cyclonedx_xml),
            ("fuzz_spdx_json", fuzz_drive::tf_spdx_json),
            ("fuzz_spdx_tag_value", fuzz_drive::tf_spdx_tag_value),
        ];
        for (target, wrapper) in wrappers {
            for entry in std::fs::read_dir(corpus.join(target)).unwrap() {
                wrapper(std::fs::read(entry.unwrap().path()).unwrap());
            }
        }
    }

    // Tests that close cargo-mutants gaps in parse_sbom and detect_format.

    fn write(dir: &tempfile::TempDir, name: &str, content: &str) -> std::path::PathBuf {
        let p = dir.path().join(name);
        std::fs::write(&p, content).unwrap();
        p
    }

    fn sized_file(dir: &tempfile::TempDir, len: u64) -> std::path::PathBuf {
        let p = dir.path().join(format!("big-{len}.cdx.json"));
        let f = std::fs::File::create(&p).unwrap();
        f.set_len(len).unwrap();
        p
    }

    fn too_large(e: &anyhow::Error) -> bool {
        matches!(
            e.downcast_ref::<BomscanError>(),
            Some(BomscanError::InputTooLarge(_))
        )
    }

    #[test]
    fn read_capped_stops_one_byte_past_the_limit() {
        assert_eq!(read_capped(&b"abcd"[..], 4).unwrap(), "abcd");
        assert_eq!(read_capped(&b""[..], 0).unwrap(), "");
        let err = read_capped(&b"abcde"[..], 4).unwrap_err();
        assert!(
            matches!(
                err.downcast_ref::<BomscanError>(),
                Some(BomscanError::InputTooLarge(5))
            ),
            "{err:#}"
        );
        // An endless source is cut off, not read forever.
        let err = read_capped(std::io::repeat(b'a'), 8).unwrap_err();
        assert!(too_large(&err), "{err:#}");
    }

    #[test]
    fn missing_sbom_reports_the_path() {
        let err = parse_sbom(Path::new("/definitely/not/here.cdx.json")).unwrap_err();
        assert!(format!("{err:#}").contains("/definitely/not/here.cdx.json"));
    }

    #[test]
    fn max_file_size_is_fifty_mebibytes() {
        assert_eq!(MAX_FILE_SIZE, 52_428_800);
    }

    #[test]
    // Large inputs: minutes under Miri, and they test limits, not memory safety.
    #[cfg_attr(miri, ignore)]
    fn file_size_limit_is_inclusive() {
        let dir = tempfile::tempdir().unwrap();
        // Exactly the limit passes the size check (and then fails to parse).
        let err = parse_sbom(&sized_file(&dir, MAX_FILE_SIZE)).unwrap_err();
        assert!(!too_large(&err), "{err:#}");
        // One byte more is rejected before reading.
        let err = parse_sbom(&sized_file(&dir, MAX_FILE_SIZE + 1)).unwrap_err();
        assert!(too_large(&err), "{err:#}");
    }

    fn cdx_with(n: usize) -> String {
        let comps = vec![r#"{"type":"library","name":"c"}"#; n].join(",");
        format!(r#"{{"bomFormat":"CycloneDX","specVersion":"1.6","components":[{comps}]}}"#)
    }

    #[test]
    // Large inputs: minutes under Miri, and they test limits, not memory safety.
    #[cfg_attr(miri, ignore)]
    fn component_limit_is_inclusive() {
        let dir = tempfile::tempdir().unwrap();
        let ok = write(&dir, "max.cdx.json", &cdx_with(MAX_COMPONENT_COUNT));
        assert_eq!(
            parse_sbom(&ok).unwrap().components.len(),
            MAX_COMPONENT_COUNT
        );
        let over = write(&dir, "over.cdx.json", &cdx_with(MAX_COMPONENT_COUNT + 1));
        let err = parse_sbom(&over).unwrap_err();
        assert!(
            matches!(
                err.downcast_ref::<BomscanError>(),
                Some(BomscanError::TooManyComponents(n)) if *n == MAX_COMPONENT_COUNT + 1
            ),
            "{err:#}"
        );
    }

    #[test]
    fn parse_sbom_reads_both_spdx_formats() {
        let dir = tempfile::tempdir().unwrap();
        let json = write(
            &dir,
            "a.spdx.json",
            r#"{"spdxVersion":"SPDX-2.3","packages":[{"name":"zlib","versionInfo":"1.3"}]}"#,
        );
        let sbom = parse_sbom(&json).unwrap();
        assert_eq!(sbom.format_detected, SourceFormat::Spdx23Json);
        assert_eq!(sbom.components[0].name, "zlib");

        let tv = write(
            &dir,
            "a.spdx",
            "SPDXVersion: SPDX-2.3\nPackageName: zlib\nPackageVersion: 1.3\n",
        );
        let sbom = parse_sbom(&tv).unwrap();
        assert_eq!(sbom.format_detected, SourceFormat::Spdx23TagValue);
        assert_eq!(sbom.components[0].name, "zlib");
    }

    #[test]
    fn every_known_extension_decides_the_format_alone() {
        // Content that content-based detection would not recognise, so only
        // the extension can decide.
        for (name, want) in [
            ("a.spdx.json", SourceFormat::Spdx23Json),
            ("a.spdx", SourceFormat::Spdx23TagValue),
            ("a.spdx.tv", SourceFormat::Spdx23TagValue),
            ("a.cdx.json", SourceFormat::CycloneDx14Json),
            ("a.bom.json", SourceFormat::CycloneDx14Json),
            ("a.cdx.xml", SourceFormat::CycloneDx14Xml),
            ("a.bom.xml", SourceFormat::CycloneDx14Xml),
        ] {
            let got = detect_format(Path::new(name), "").unwrap();
            assert_eq!(got, want, "{name}");
        }
    }

    #[test]
    fn xml_content_detection_needs_both_markup_and_cyclonedx() {
        let p = Path::new("sbom");
        assert_eq!(
            detect_format(p, "<bom xmlns=\"http://cyclonedx.org/schema/bom/1.6\"/>").unwrap(),
            SourceFormat::CycloneDx14Xml
        );
        assert!(detect_format(p, "<html><body/></html>").is_err());
        assert!(detect_format(p, "cyclonedx but no markup").is_err());
    }
}
