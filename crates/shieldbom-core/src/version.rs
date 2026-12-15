//! Version comparison utilities for vulnerability matching.
//!
//! Handles semantic versioning, pre-release versions, and NVD-style version ranges.

use std::cmp::Ordering;
use std::fmt;

/// A parsed semantic version with optional pre-release tag.
///
/// Supports formats like:
/// - `1.2.3`
/// - `1.2.3-alpha.1`
/// - `1.2.3-rc1`
/// - `1.2` (treated as `1.2.0`)
/// - `1` (treated as `1.0.0`)
/// - `1.0.1g`, `1.0.2zh` (OpenSSL-style letter releases: `1.0.1 < 1.0.1a <
///   1.0.1z < 1.0.1za < 1.0.2`)
/// - `1.2.3.4` (a fourth segment, common in firmware; compared, never dropped)
///
/// Equality is defined by the order (`a == b` exactly when `a.cmp(b)` is
/// `Equal`), so `1.0.0-1 == 1.0.0-01`.
#[derive(Debug, Clone)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    /// Fourth segment (`4` in `1.2.3.4`); 0 when absent, so `1.2.3 == 1.2.3.0`.
    pub build: u64,
    /// Letter release suffix on the last numeric part (`g` in `1.0.1g`).
    /// Sorts after the bare version.
    pub letter: Option<String>,
    pub pre: Option<String>,
}

/// Split a numeric version part with an optional OpenSSL-style letter
/// release (`1g` -> (1, Some("g"))). Only 1-2 lowercase letters are taken,
/// and not `rc`, so pre-release spellings like `1rc` or `0beta` stay
/// unparseable instead of being ordered after the release.
///
/// Known limitation: the letter is always read the OpenSSL way, as a later
/// release (also right for libjpeg `9e` or tzdata `2024a`). A project that
/// writes a pre-release as a bare letter (`2.0b` for a beta of 2.0) is
/// ordered wrongly: `2.0b` sorts after `2.0`, so a CVE fixed in 2.0 can be
/// missed on `2.0b`. Spellings with digits (`2.0b1`, `8.0p1`) are not parsed.
fn parse_numeric_part(s: &str) -> Option<(u64, Option<String>)> {
    let digits_end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    let (num, rest) = s.split_at(digits_end);
    let num = num.parse::<u64>().ok()?;
    if rest.is_empty() {
        return Some((num, None));
    }
    if rest.len() <= 2 && rest != "rc" && rest.bytes().all(|b| b.is_ascii_lowercase()) {
        return Some((num, Some(rest.to_string())));
    }
    None
}

impl SemVer {
    /// Parse a version string into a SemVer.
    /// Returns None if the string cannot be parsed at all.
    pub fn parse(input: &str) -> Option<Self> {
        let input = input.trim().trim_start_matches('v').trim_start_matches('V');

        if input.is_empty() {
            return None;
        }

        // Split off pre-release: "1.2.3-alpha" -> ("1.2.3", Some("alpha"))
        let (version_part, pre) = if let Some(idx) = input.find('-') {
            let pre_str = &input[idx + 1..];
            (
                &input[..idx],
                if pre_str.is_empty() {
                    None
                } else {
                    Some(pre_str.to_string())
                },
            )
        } else {
            (input, None)
        };

        let parts: Vec<&str> = version_part.split('.').collect();
        if parts.is_empty() || parts.len() > 4 {
            return None;
        }

        // A letter release is only accepted on the last part ("1.0.1g",
        // "1.2.3.4a"), not in the middle ("1.0a.1").
        let last = parts.len() - 1;
        let mut nums = [0u64; 4];
        let mut letter = None;
        for (i, part) in parts.iter().enumerate() {
            let (n, l) = parse_numeric_part(part)?;
            if l.is_some() && i != last {
                return None;
            }
            nums[i] = n;
            letter = l;
        }

        Some(SemVer {
            major: nums[0],
            minor: nums[1],
            patch: nums[2],
            build: nums[3],
            letter,
            pre,
        })
    }

    /// Returns true if this is a pre-release version.
    pub fn is_prerelease(&self) -> bool {
        self.pre.is_some()
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if self.build != 0 {
            write!(f, ".{}", self.build)?;
        }
        if let Some(letter) = &self.letter {
            write!(f, "{}", letter)?;
        }
        if let Some(pre) = &self.pre {
            write!(f, "-{}", pre)?;
        }
        Ok(())
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.major.cmp(&other.major) {
            Ordering::Equal => {}
            ord => return ord,
        }
        match self.minor.cmp(&other.minor) {
            Ordering::Equal => {}
            ord => return ord,
        }
        match self.patch.cmp(&other.patch) {
            Ordering::Equal => {}
            ord => return ord,
        }
        match self.build.cmp(&other.build) {
            Ordering::Equal => {}
            ord => return ord,
        }
        // Letter releases come after the bare version, shorter first:
        // 1.0.1 < 1.0.1a < 1.0.1z < 1.0.1za
        let letter_key = |l: &Option<String>| l.as_ref().map(|s| (s.len(), s.clone()));
        match letter_key(&self.letter).cmp(&letter_key(&other.letter)) {
            Ordering::Equal => {}
            ord => return ord,
        }

        // Pre-release versions have lower precedence than release versions.
        // 1.0.0-alpha < 1.0.0
        match (&self.pre, &other.pre) {
            (None, None) => Ordering::Equal,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (Some(a), Some(b)) => compare_pre_release(a, b),
        }
    }
}

impl PartialEq for SemVer {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for SemVer {}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Compare pre-release identifiers.
/// Split by '.' and compare each segment numerically if possible, otherwise lexicographically.
fn compare_pre_release(a: &str, b: &str) -> Ordering {
    let a_parts: Vec<&str> = a.split('.').collect();
    let b_parts: Vec<&str> = b.split('.').collect();

    for (ap, bp) in a_parts.iter().zip(b_parts.iter()) {
        let ord = match (ap.parse::<u64>(), bp.parse::<u64>()) {
            (Ok(an), Ok(bn)) => an.cmp(&bn),
            (Ok(_), Err(_)) => Ordering::Less,
            (Err(_), Ok(_)) => Ordering::Greater,
            (Err(_), Err(_)) => ap.cmp(bp),
        };
        if ord != Ordering::Equal {
            return ord;
        }
    }

    a_parts.len().cmp(&b_parts.len())
}

/// NVD-style version range for CPE matching.
///
/// Represents conditions like:
/// - versionStartIncluding: "1.0.0", versionEndExcluding: "1.5.3"
///   meaning: affected if 1.0.0 <= version < 1.5.3
#[derive(Debug, Clone)]
pub struct VersionRange {
    pub start_including: Option<SemVer>,
    pub start_excluding: Option<SemVer>,
    pub end_including: Option<SemVer>,
    pub end_excluding: Option<SemVer>,
    /// A boundary was given but could not be parsed. The range is then not
    /// comparable: dropping the boundary would widen it (v0.3.2 reported
    /// Heartbleed, `>=1.0.1, <1.0.1g`, on OpenSSL 3.0.8).
    pub unparsed: bool,
}

impl VersionRange {
    /// Create a range from NVD-style version boundary strings.
    /// A boundary that is present but unparseable sets `unparsed`.
    pub fn from_nvd(
        start_including: Option<&str>,
        start_excluding: Option<&str>,
        end_including: Option<&str>,
        end_excluding: Option<&str>,
    ) -> Self {
        let mut unparsed = false;
        let mut parse = |s: Option<&str>| {
            let s = s?;
            let v = SemVer::parse(s);
            if v.is_none() {
                unparsed = true;
            }
            v
        };
        let start_including = parse(start_including);
        let start_excluding = parse(start_excluding);
        let end_including = parse(end_including);
        let end_excluding = parse(end_excluding);
        Self {
            start_including,
            start_excluding,
            end_including,
            end_excluding,
            unparsed,
        }
    }

    /// Check whether a version falls within this range.
    /// Always false when a boundary could not be parsed (`unparsed`); callers
    /// must check that first rather than read false as "not affected".
    pub fn contains(&self, version: &SemVer) -> bool {
        if self.unparsed {
            return false;
        }
        // Check lower bound
        if let Some(ref start) = self.start_including {
            if version < start {
                return false;
            }
        }
        if let Some(ref start) = self.start_excluding {
            if version <= start {
                return false;
            }
        }

        // Check upper bound
        if let Some(ref end) = self.end_including {
            if version > end {
                return false;
            }
        }
        if let Some(ref end) = self.end_excluding {
            if version >= end {
                return false;
            }
        }

        true
    }

    /// Returns true if this range has no bounds at all (matches everything).
    /// A range with an unparseable boundary is not unbounded.
    pub fn is_unbounded(&self) -> bool {
        !self.unparsed
            && self.start_including.is_none()
            && self.start_excluding.is_none()
            && self.end_including.is_none()
            && self.end_excluding.is_none()
    }
}

/// Suffixes NVD adds to vendor and product names.
pub(crate) const NVD_NAME_SUFFIXES: [&str; 5] = [
    "_project",
    "_software_foundation",
    "_developers",
    "_team",
    "_org",
];

/// Fuzzy vendor matching for CPE strings.
///
/// Handles common discrepancies between CPE vendor names and actual package names:
/// - "openssl" vs "openssl_project"
/// - "apache" vs "apache_software_foundation"
/// - "busybox" vs "busybox_project"
pub fn fuzzy_vendor_match(cpe_vendor: &str, component_name: &str) -> bool {
    let cpe_v = normalize_vendor(cpe_vendor);
    let comp_n = normalize_vendor(component_name);

    // An empty name is a prefix of everything: it would match every vendor.
    if cpe_v.trim_matches('_').is_empty() || comp_n.trim_matches('_').is_empty() {
        return false;
    }

    // Exact match after normalization
    if cpe_v == comp_n {
        return true;
    }

    // Check if one is a prefix/suffix of the other (handles "_project", "_software_foundation")
    if cpe_v.starts_with(&comp_n) || comp_n.starts_with(&cpe_v) {
        return true;
    }

    // Check common suffixes that NVD adds
    for suffix in NVD_NAME_SUFFIXES {
        if cpe_v.strip_suffix(suffix) == Some(comp_n.as_str()) {
            return true;
        }
        if comp_n.strip_suffix(suffix) == Some(cpe_v.as_str()) {
            return true;
        }
    }

    false
}

/// Normalize a vendor/product name for comparison.
fn normalize_vendor(name: &str) -> String {
    name.to_lowercase().replace(['-', ' '], "_")
}

/// Extract vendor and product from a CPE 2.3 URI string.
///
/// CPE 2.3 format: cpe:2.3:part:vendor:product:version:update:edition:language:...
/// Example: cpe:2.3:a:openssl_project:openssl:1.1.1:*:*:*:*:*:*:*
pub fn parse_cpe_parts(cpe: &str) -> Option<CpeParts> {
    let parts: Vec<&str> = cpe.split(':').collect();
    if parts.first() != Some(&"cpe") {
        return None;
    }

    // CPE 2.3 format: cpe:2.3:part:vendor:product:version:...
    // CPE 2.2 format: cpe:/part:vendor:product[:version[:...]]
    let (vendor, product, version) = match parts.get(1) {
        Some(&"2.3") if parts.len() >= 6 => (parts[3], parts[4], parts[5]),
        Some(p) if p.starts_with('/') && parts.len() >= 4 => {
            (parts[2], parts[3], parts.get(4).copied().unwrap_or("*"))
        }
        _ => return None,
    };

    Some(CpeParts {
        vendor: vendor.to_string(),
        product: product.to_string(),
        version: if version == "*" || version.is_empty() {
            None
        } else {
            Some(version.to_string())
        },
    })
}

/// Parsed components from a CPE string.
#[derive(Debug, Clone)]
pub struct CpeParts {
    pub vendor: String,
    pub product: String,
    pub version: Option<String>,
}

// ---------------------------------------------------------------------------
// Kani proof harnesses (skills/rust-kani). Run: cargo kani -p shieldbom-core
// Bounds are stated per harness; every harness carries cover checks so an
// over-constrained assumption cannot pass vacuously.
// ---------------------------------------------------------------------------

#[cfg(kani)]
mod proofs {
    use super::*;

    /// A numeric version with symbolic segments. Segments are `u8` widened to
    /// `u64`: the comparison is segment-wise, so the width does not change
    /// the logic, and it keeps the solver fast.
    fn any_numeric() -> SemVer {
        SemVer {
            major: u64::from(kani::any::<u8>()),
            minor: u64::from(kani::any::<u8>()),
            patch: u64::from(kani::any::<u8>()),
            build: u64::from(kani::any::<u8>()),
            letter: None,
            pre: None,
        }
    }

    /// Bound: all numeric versions with four segments in 0..=255.
    /// `Ord` agrees with `Eq` and is antisymmetric.
    #[kani::proof]
    fn order_agrees_with_eq() {
        let a = any_numeric();
        let b = any_numeric();
        let ord = a.cmp(&b);
        assert_eq!(ord == Ordering::Equal, a == b);
        assert_eq!(b.cmp(&a), ord.reverse());
        kani::cover!(ord == Ordering::Less);
        kani::cover!(ord == Ordering::Equal);
        kani::cover!(a.build != b.build && a.patch == b.patch);
    }

    /// Bound: numeric versions with segments in 0..=255.
    /// `[lo, hi)` contains a version exactly when `lo <= v < hi`.
    #[kani::proof]
    fn half_open_range_agrees_with_order() {
        let lo = any_numeric();
        let hi = any_numeric();
        let v = any_numeric();
        let range = VersionRange {
            start_including: Some(lo.clone()),
            start_excluding: None,
            end_including: None,
            end_excluding: Some(hi.clone()),
            unparsed: false,
        };
        assert_eq!(range.contains(&v), lo <= v && v < hi);
        kani::cover!(range.contains(&v));
        kani::cover!(!range.contains(&v) && lo <= v);
    }

    /// Bound: any range shape. A range with an unparsed bound matches nothing.
    #[kani::proof]
    fn unparsed_range_matches_nothing() {
        let v = any_numeric();
        let bound = || {
            if kani::any() {
                Some(any_numeric())
            } else {
                None
            }
        };
        let range = VersionRange {
            start_including: bound(),
            start_excluding: bound(),
            end_including: bound(),
            end_excluding: bound(),
            unparsed: true,
        };
        assert!(!range.contains(&v));
        assert!(!range.is_unbounded());
    }

    /// Bound: every input of exactly 3 bytes. `parse_numeric_part` never
    /// panics, and what it accepts is digits plus at most a 2-letter
    /// lowercase suffix that is not "rc".
    #[kani::proof]
    #[kani::unwind(5)]
    fn numeric_part_is_total() {
        let bytes: [u8; 3] = kani::any();
        let Ok(s) = std::str::from_utf8(&bytes) else {
            return;
        };
        if let Some((n, letter)) = parse_numeric_part(s) {
            assert!(n <= 999);
            if let Some(l) = letter {
                assert!(!l.is_empty() && l.len() <= 2 && l != "rc");
                assert!(l.bytes().all(|b| b.is_ascii_lowercase()));
            }
        }
        kani::cover!(parse_numeric_part(s).is_some());
        kani::cover!(matches!(parse_numeric_part(s), Some((_, Some(_)))));
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // -- Regression tests from the property suite and review (2026-12) --

    /// `Ord` and `Eq` must agree: a numerically equal pre-release ("01" vs
    /// "1") compared Equal but was `!=`, so `==` and sorting disagreed.
    #[test]
    fn test_order_agrees_with_eq_for_numeric_prerelease() {
        let a = SemVer::parse("1.0.0-1").unwrap();
        let b = SemVer::parse("1.0.0-01").unwrap();
        assert_eq!(a.cmp(&b), Ordering::Equal);
        assert_eq!(a, b);
    }

    /// The fourth segment counts: dropping it made `1.2.3.4` equal to
    /// `1.2.3.5`, so `< 1.2.3.5` missed `1.2.3.4` (a false negative).
    #[test]
    fn test_fourth_segment_is_compared() {
        let a = SemVer::parse("1.2.3.4").unwrap();
        let b = SemVer::parse("1.2.3.5").unwrap();
        assert!(a < b);
        assert_ne!(a, b);
        let range = VersionRange::from_nvd(None, None, None, Some("1.2.3.5"));
        assert!(range.contains(&a));
        assert!(!range.contains(&b));
        assert_eq!(a.to_string(), "1.2.3.4");
        assert_eq!(
            SemVer::parse("1.2.3.0").unwrap(),
            SemVer::parse("1.2.3").unwrap()
        );
    }

    #[test]
    fn test_fourth_segment_can_carry_a_letter() {
        let v = SemVer::parse("1.2.3.4a").unwrap();
        assert!(v > SemVer::parse("1.2.3.4").unwrap());
        assert!(v < SemVer::parse("1.2.3.5").unwrap());
        assert!(SemVer::parse("1.2.3a.4").is_none());
    }

    #[test]
    fn test_five_segments_are_unparseable() {
        assert!(SemVer::parse("1.2.3.4.5").is_none());
    }

    /// A nameless component says nothing about its vendor.
    #[test]
    fn test_empty_name_matches_no_vendor() {
        assert!(!fuzzy_vendor_match("openssl", ""));
        assert!(!fuzzy_vendor_match("", "openssl"));
        assert!(!fuzzy_vendor_match("", ""));
        assert!(!fuzzy_vendor_match(" ", "openssl"));
    }

    #[test]
    fn test_parse_cpe22() {
        let cpe = parse_cpe_parts("cpe:/a:openssl:openssl:1.0.1f").unwrap();
        assert_eq!(cpe.vendor, "openssl");
        assert_eq!(cpe.product, "openssl");
        assert_eq!(cpe.version.as_deref(), Some("1.0.1f"));

        let cpe = parse_cpe_parts("cpe:/a:busybox_project:busybox").unwrap();
        assert_eq!(cpe.vendor, "busybox_project");
        assert_eq!(cpe.product, "busybox");
        assert_eq!(cpe.version, None);

        let cpe = parse_cpe_parts("cpe:/o:linux:linux_kernel:5.10:rc1").unwrap();
        assert_eq!(cpe.vendor, "linux");
        assert_eq!(cpe.version.as_deref(), Some("5.10"));

        assert!(parse_cpe_parts("cpe:/a:openssl").is_none());
        assert!(parse_cpe_parts("cpe:2.3:a:openssl").is_none());
    }

    // -- SemVer parsing tests --

    #[test]
    fn test_parse_basic() {
        let v = SemVer::parse("1.2.3").unwrap();
        assert_eq!(v.major, 1);
        assert_eq!(v.minor, 2);
        assert_eq!(v.patch, 3);
        assert_eq!(v.pre, None);
    }

    #[test]
    fn test_parse_with_v_prefix() {
        let v = SemVer::parse("v2.0.1").unwrap();
        assert_eq!(v.major, 2);
        assert_eq!(v.minor, 0);
        assert_eq!(v.patch, 1);
    }

    #[test]
    fn test_parse_two_parts() {
        let v = SemVer::parse("1.2").unwrap();
        assert_eq!(v.major, 1);
        assert_eq!(v.minor, 2);
        assert_eq!(v.patch, 0);
    }

    #[test]
    fn test_parse_single_part() {
        let v = SemVer::parse("5").unwrap();
        assert_eq!(v.major, 5);
        assert_eq!(v.minor, 0);
        assert_eq!(v.patch, 0);
    }

    #[test]
    fn test_parse_prerelease() {
        let v = SemVer::parse("1.0.0-alpha.1").unwrap();
        assert_eq!(v.major, 1);
        assert_eq!(v.minor, 0);
        assert_eq!(v.patch, 0);
        assert_eq!(v.pre, Some("alpha.1".to_string()));
        assert!(v.is_prerelease());
    }

    #[test]
    fn release_versions_are_not_prereleases() {
        for v in ["1.0.0", "1.2.3.4", "1.1.1k", "5"] {
            assert!(!SemVer::parse(v).unwrap().is_prerelease(), "{v}");
        }
    }

    #[test]
    fn test_parse_rc() {
        let v = SemVer::parse("3.2.1-rc2").unwrap();
        assert_eq!(v.pre, Some("rc2".to_string()));
    }

    #[test]
    fn test_parse_empty() {
        assert!(SemVer::parse("").is_none());
    }

    #[test]
    fn test_parse_garbage() {
        assert!(SemVer::parse("not-a-version").is_none());
    }

    // -- SemVer ordering tests --

    #[test]
    fn test_ordering_basic() {
        let v1 = SemVer::parse("1.0.0").unwrap();
        let v2 = SemVer::parse("2.0.0").unwrap();
        assert!(v1 < v2);
    }

    #[test]
    fn test_ordering_minor() {
        let v1 = SemVer::parse("1.2.0").unwrap();
        let v2 = SemVer::parse("1.3.0").unwrap();
        assert!(v1 < v2);
    }

    #[test]
    fn test_ordering_patch() {
        let v1 = SemVer::parse("1.0.1").unwrap();
        let v2 = SemVer::parse("1.0.2").unwrap();
        assert!(v1 < v2);
    }

    #[test]
    fn test_ordering_prerelease_vs_release() {
        // Pre-release < release for same version
        let pre = SemVer::parse("1.0.0-alpha").unwrap();
        let rel = SemVer::parse("1.0.0").unwrap();
        assert!(pre < rel);
    }

    #[test]
    fn test_ordering_prerelease_alpha_vs_beta() {
        let alpha = SemVer::parse("1.0.0-alpha").unwrap();
        let beta = SemVer::parse("1.0.0-beta").unwrap();
        assert!(alpha < beta);
    }

    #[test]
    fn test_ordering_prerelease_numeric() {
        let rc1 = SemVer::parse("1.0.0-rc.1").unwrap();
        let rc2 = SemVer::parse("1.0.0-rc.2").unwrap();
        assert!(rc1 < rc2);
    }

    #[test]
    fn test_ordering_equal() {
        let v1 = SemVer::parse("1.2.3").unwrap();
        let v2 = SemVer::parse("1.2.3").unwrap();
        assert_eq!(v1, v2);
    }

    // -- VersionRange tests --

    #[test]
    fn test_range_start_including_end_excluding() {
        // Affected: 1.0.0 <= v < 1.5.0
        let range = VersionRange::from_nvd(Some("1.0.0"), None, None, Some("1.5.0"));

        assert!(range.contains(&SemVer::parse("1.0.0").unwrap()));
        assert!(range.contains(&SemVer::parse("1.2.3").unwrap()));
        assert!(range.contains(&SemVer::parse("1.4.9").unwrap()));
        assert!(!range.contains(&SemVer::parse("1.5.0").unwrap()));
        assert!(!range.contains(&SemVer::parse("0.9.9").unwrap()));
        assert!(!range.contains(&SemVer::parse("2.0.0").unwrap()));
    }

    #[test]
    fn test_range_start_excluding_end_including() {
        // Affected: 1.0.0 < v <= 2.0.0
        let range = VersionRange::from_nvd(None, Some("1.0.0"), Some("2.0.0"), None);

        assert!(!range.contains(&SemVer::parse("1.0.0").unwrap()));
        assert!(range.contains(&SemVer::parse("1.0.1").unwrap()));
        assert!(range.contains(&SemVer::parse("2.0.0").unwrap()));
        assert!(!range.contains(&SemVer::parse("2.0.1").unwrap()));
    }

    #[test]
    fn test_range_only_end_excluding() {
        // Affected: v < 3.0.0 (all versions before 3.0.0)
        let range = VersionRange::from_nvd(None, None, None, Some("3.0.0"));

        assert!(range.contains(&SemVer::parse("0.1.0").unwrap()));
        assert!(range.contains(&SemVer::parse("2.9.9").unwrap()));
        assert!(!range.contains(&SemVer::parse("3.0.0").unwrap()));
    }

    #[test]
    fn test_range_unbounded() {
        let range = VersionRange::from_nvd(None, None, None, None);
        assert!(range.is_unbounded());
        assert!(range.contains(&SemVer::parse("99.99.99").unwrap()));
    }

    #[test]
    fn test_range_with_prerelease() {
        let range = VersionRange::from_nvd(Some("1.0.0"), None, None, Some("1.5.0"));

        // 1.0.0-alpha < 1.0.0, so it should NOT be in range
        assert!(!range.contains(&SemVer::parse("1.0.0-alpha").unwrap()));
        // 1.5.0-rc1 < 1.5.0, so it IS in range
        assert!(range.contains(&SemVer::parse("1.5.0-rc1").unwrap()));
    }

    // -- Fuzzy vendor matching tests --

    #[test]
    fn test_fuzzy_vendor_exact() {
        assert!(fuzzy_vendor_match("openssl", "openssl"));
    }

    #[test]
    fn test_fuzzy_vendor_project_suffix() {
        assert!(fuzzy_vendor_match("openssl_project", "openssl"));
        assert!(fuzzy_vendor_match("openssl", "openssl_project"));
    }

    #[test]
    fn test_fuzzy_vendor_foundation_suffix() {
        assert!(fuzzy_vendor_match("apache_software_foundation", "apache"));
    }

    #[test]
    fn test_fuzzy_vendor_case_insensitive() {
        assert!(fuzzy_vendor_match("OpenSSL", "openssl"));
    }

    #[test]
    fn test_fuzzy_vendor_hyphen_vs_underscore() {
        assert!(fuzzy_vendor_match("my-project", "my_project"));
    }

    #[test]
    fn test_fuzzy_vendor_no_match() {
        assert!(!fuzzy_vendor_match("curl", "openssl"));
    }

    #[test]
    fn test_fuzzy_vendor_busybox() {
        assert!(fuzzy_vendor_match("busybox_project", "busybox"));
    }

    // -- CPE parsing tests --

    #[test]
    fn test_parse_cpe_23() {
        let cpe = parse_cpe_parts("cpe:2.3:a:openssl_project:openssl:1.1.1:*:*:*:*:*:*:*").unwrap();
        assert_eq!(cpe.vendor, "openssl_project");
        assert_eq!(cpe.product, "openssl");
        assert_eq!(cpe.version, Some("1.1.1".to_string()));
    }

    #[test]
    fn test_parse_cpe_23_wildcard_version() {
        let cpe = parse_cpe_parts("cpe:2.3:a:busybox_project:busybox:*:*:*:*:*:*:*:*").unwrap();
        assert_eq!(cpe.vendor, "busybox_project");
        assert_eq!(cpe.product, "busybox");
        assert_eq!(cpe.version, None);
    }

    #[test]
    fn test_parse_cpe_invalid() {
        assert!(parse_cpe_parts("not-a-cpe").is_none());
    }

    // -- OpenSSL-style letter releases (v0.3.3) --

    #[test]
    fn test_parse_letter_release() {
        let v = SemVer::parse("1.0.1g").unwrap();
        assert_eq!((v.major, v.minor, v.patch), (1, 0, 1));
        assert_eq!(v.letter.as_deref(), Some("g"));
        assert_eq!(v.pre, None);
        assert_eq!(v.to_string(), "1.0.1g");
        assert_eq!(
            SemVer::parse("1.0.2zh").unwrap().letter.as_deref(),
            Some("zh")
        );
        assert_eq!(
            SemVer::parse("0.9.8t").unwrap().letter.as_deref(),
            Some("t")
        );
    }

    #[test]
    fn test_parse_letter_release_rejects_other_suffixes() {
        // Pre-release spellings must not sort after the release.
        assert!(SemVer::parse("1.0.0rc").is_none());
        assert!(SemVer::parse("1.0.0beta").is_none());
        assert!(SemVer::parse("1.0.0rc1").is_none());
        assert!(SemVer::parse("1.0.0G").is_none());
        // Only on the last part.
        assert!(SemVer::parse("1.0a.1").is_none());
        assert!(SemVer::parse("1.2.3a.4").is_none());
        // Dates are still not versions.
        assert!(SemVer::parse("2024-05-20").is_some_and(|v| v.major == 2024));
    }

    #[test]
    fn test_letter_release_edge_cases() {
        let p = |s| SemVer::parse(s).unwrap();
        // Two parts: the letter belongs to the last given part.
        assert_eq!(p("1.0g"), p("1.0.0g"));
        // Debian revision is read as a pre-release of the letter release.
        assert!(p("0.9.8b") < p("0.9.8c-1"));
        assert!(p("0.9.8c-1") < p("0.9.8c"));
        // Known limitation (see parse_numeric_part): a bare letter is a
        // later release, never a pre-release.
        assert!(p("2.0b") > p("2.0"));
    }

    #[test]
    fn test_ordering_letter_release() {
        let p = |s| SemVer::parse(s).unwrap();
        assert!(p("1.0.1") < p("1.0.1a"));
        assert!(p("1.0.1a") < p("1.0.1g"));
        assert!(p("1.0.1z") < p("1.0.1za"));
        assert!(p("1.0.2zh") < p("1.0.3"));
        assert!(p("1.0.1zz") < p("1.0.2"));
        assert!(p("0.9.8zh") < p("1.0.0"));
        assert!(p("3.0.8") > p("1.0.1g"));
    }

    #[test]
    fn test_range_letter_bounds() {
        // Regression (v0.3.2): "1.0.1g" did not parse and the bound was
        // dropped, so Heartbleed's range matched OpenSSL 3.0.8.
        let heartbleed = VersionRange::from_nvd(Some("1.0.1"), None, None, Some("1.0.1g"));
        assert!(!heartbleed.unparsed);
        assert!(heartbleed.contains(&SemVer::parse("1.0.1f").unwrap()));
        assert!(heartbleed.contains(&SemVer::parse("1.0.1").unwrap()));
        assert!(!heartbleed.contains(&SemVer::parse("1.0.1g").unwrap()));
        assert!(!heartbleed.contains(&SemVer::parse("3.0.8").unwrap()));

        let upto = VersionRange::from_nvd(None, None, Some("0.9.8t"), None);
        assert!(!upto.contains(&SemVer::parse("3.0.8").unwrap()));
        assert!(upto.contains(&SemVer::parse("0.9.8t").unwrap()));
    }

    #[test]
    fn test_range_unparseable_bound_is_not_dropped() {
        let r = VersionRange::from_nvd(Some("1.0.0"), None, None, Some("2.4.x"));
        let r2 = VersionRange::from_nvd(None, None, Some("not a version"), None);
        for r in [r, r2] {
            assert!(r.unparsed);
            assert!(!r.is_unbounded());
            assert!(!r.contains(&SemVer::parse("3.0.8").unwrap()));
        }
    }

    #[test]
    fn test_display_semver() {
        assert_eq!(SemVer::parse("1.2.3").unwrap().to_string(), "1.2.3");
        assert_eq!(
            SemVer::parse("1.0.0-beta.1").unwrap().to_string(),
            "1.0.0-beta.1"
        );
    }
}
