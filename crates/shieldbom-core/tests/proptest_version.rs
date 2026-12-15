//! Property tests for `shieldbom_core::version` (skills/rust-proptest).
//!
//! These encode the invariants vulnerability matching relies on, not the
//! implementation: a total order that agrees with equality, a parse that
//! never panics and round-trips through `Display`, ranges that agree with
//! the order, and vendor matching that is symmetric and never matches
//! everything.

use std::cmp::Ordering;

use proptest::prelude::*;
use shieldbom_core::version::{fuzzy_vendor_match, parse_cpe_parts, SemVer, VersionRange};

/// Version strings as they appear in SBOMs: 1-4 numeric parts, an optional
/// OpenSSL letter on the last one, an optional pre-release.
fn arb_version_string() -> impl Strategy<Value = String> {
    (
        prop::collection::vec(0u64..1_000, 1..=3),
        prop::option::of("[a-z]{1,2}"),
        prop::option::of("[0-9A-Za-z]{1,6}(\\.[0-9A-Za-z]{1,6}){0,2}"),
    )
        .prop_map(|(nums, letter, pre)| {
            let mut s = nums
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(".");
            if let Some(l) = letter.filter(|l| l != "rc") {
                s.push_str(&l);
            }
            if let Some(p) = pre {
                s.push('-');
                s.push_str(&p);
            }
            s
        })
}

fn arb_semver() -> impl Strategy<Value = SemVer> {
    arb_version_string().prop_filter_map("parses", |s| SemVer::parse(&s))
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 1024, .. ProptestConfig::default() })]

    /// Untrusted version strings from SBOMs and feeds never panic the parser.
    #[test]
    fn parse_never_panics(input in "\\PC{0,40}") {
        let _ = SemVer::parse(&input);
    }

    /// What the parser accepts, it prints in a form it reads back identically.
    #[test]
    fn display_round_trips(v in arb_semver()) {
        let printed = v.to_string();
        prop_assert_eq!(SemVer::parse(&printed), Some(v));
    }

    /// `Ord` must agree with `Eq`: a BTreeMap or a dedup over versions is
    /// otherwise silently wrong.
    #[test]
    fn order_agrees_with_equality(a in arb_semver(), b in arb_semver()) {
        prop_assert_eq!(a.cmp(&b) == Ordering::Equal, a == b, "{} vs {}", a, b);
    }

    #[test]
    fn order_is_antisymmetric(a in arb_semver(), b in arb_semver()) {
        prop_assert_eq!(a.cmp(&b), b.cmp(&a).reverse());
    }

    #[test]
    fn order_is_transitive(a in arb_semver(), b in arb_semver(), c in arb_semver()) {
        let mut v = [a, b, c];
        v.sort();
        prop_assert!(v[0] <= v[1] && v[1] <= v[2] && v[0] <= v[2]);
    }

    /// A pre-release sorts before its release (1.0.0-rc1 < 1.0.0).
    #[test]
    fn prerelease_sorts_before_release(
        v in arb_semver(),
        pre in "[0-9A-Za-z]{1,6}(\\.[0-9A-Za-z]{1,6}){0,2}",
    ) {
        // Build the pre-release directly: filtering arb_semver() for one
        // rejected about half the cases and tripped proptest's reject limit.
        let release = SemVer { pre: None, ..v.clone() };
        let prerelease = SemVer { pre: Some(pre), ..v };
        prop_assert!(prerelease < release);
    }

    /// `[lo, hi)` contains exactly the versions the order puts between them.
    #[test]
    fn half_open_range_agrees_with_order(
        lo in arb_version_string(),
        hi in arb_version_string(),
        v in arb_semver(),
    ) {
        let range = VersionRange::from_nvd(Some(&lo), None, None, Some(&hi));
        let (Some(lo), Some(hi)) = (SemVer::parse(&lo), SemVer::parse(&hi)) else {
            // An unparseable bound makes the range match nothing.
            prop_assert!(!range.contains(&v));
            return Ok(());
        };
        prop_assert_eq!(range.contains(&v), lo <= v && v < hi);
    }

    /// `(lo, hi]` likewise.
    #[test]
    fn open_closed_range_agrees_with_order(lo in arb_semver(), hi in arb_semver(), v in arb_semver()) {
        let range = VersionRange::from_nvd(None, Some(&lo.to_string()), Some(&hi.to_string()), None);
        prop_assert_eq!(range.contains(&v), lo < v && v <= hi);
    }

    /// An unparseable bound never matches: dropping it would widen the range
    /// and report CVEs on versions outside it.
    #[test]
    fn unparseable_bound_matches_nothing(junk in "[^0-9vV ]{1,8}", v in arb_semver()) {
        prop_assume!(SemVer::parse(&junk).is_none());
        let range = VersionRange::from_nvd(None, None, None, Some(&junk));
        prop_assert!(!range.contains(&v));
        prop_assert!(!range.is_unbounded());
    }

    #[test]
    fn vendor_match_is_symmetric(a in "[A-Za-z_ -]{0,20}", b in "[A-Za-z_ -]{0,20}") {
        prop_assert_eq!(fuzzy_vendor_match(&a, &b), fuzzy_vendor_match(&b, &a));
    }

    #[test]
    fn vendor_match_is_reflexive_and_case_blind(a in "[A-Za-z][A-Za-z_ -]{0,19}") {
        prop_assert!(fuzzy_vendor_match(&a, &a));
        prop_assert!(fuzzy_vendor_match(&a.to_uppercase(), &a.to_lowercase()));
    }

    /// A component without a name says nothing about its vendor; matching it
    /// would attach every CVE in the feed to it.
    #[test]
    fn empty_name_matches_no_vendor(vendor in "[a-z][a-z0-9_]{0,20}") {
        prop_assert!(!fuzzy_vendor_match(&vendor, ""));
        prop_assert!(!fuzzy_vendor_match("", &vendor));
    }

    #[test]
    fn cpe_parse_never_panics(input in "\\PC{0,80}") {
        let _ = parse_cpe_parts(&input);
    }

    /// CPE 2.3 and CPE 2.2 name the same vendor, product and version.
    #[test]
    fn cpe_22_and_23_agree(
        vendor in "[a-z][a-z0-9_]{0,12}",
        product in "[a-z][a-z0-9_]{0,12}",
        version in "[0-9]{1,2}(\\.[0-9]{1,2}){0,2}[a-z]?",
    ) {
        let v23 = parse_cpe_parts(&format!("cpe:2.3:a:{vendor}:{product}:{version}:*:*:*:*:*:*:*"));
        let v22 = parse_cpe_parts(&format!("cpe:/a:{vendor}:{product}:{version}"));
        let (Some(v23), Some(v22)) = (v23, v22) else {
            return Err(TestCaseError::fail("a well-formed CPE was not parsed"));
        };
        prop_assert_eq!(&v22.vendor, &vendor);
        prop_assert_eq!(&v22.product, &product);
        prop_assert_eq!(v22.version.as_deref(), Some(version.as_str()));
        prop_assert_eq!(v23.vendor, v22.vendor);
        prop_assert_eq!(v23.product, v22.product);
        prop_assert_eq!(v23.version, v22.version);
    }
}
