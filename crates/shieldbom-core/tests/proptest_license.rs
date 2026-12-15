//! Property tests for `shieldbom_core::license::check` (skills/rust-proptest).

use proptest::prelude::*;
use shieldbom_core::license;
use shieldbom_core::models::{Component, LicenseIssueType, SourceFormat};

const PERMISSIVE: [&str; 6] = ["MIT", "Apache-2.0", "BSD-3-Clause", "ISC", "Zlib", "0BSD"];
const COPYLEFT: [&str; 5] = [
    "GPL-2.0-only",
    "GPL-3.0-or-later",
    "AGPL-3.0-only",
    "LGPL-2.1-only",
    "MPL-2.0",
];

fn component(name: String, licenses: Vec<String>) -> Component {
    Component {
        name,
        version: "1.0.0".to_string(),
        supplier: None,
        cpe: None,
        purl: None,
        licenses,
        hashes: Vec::new(),
        source_format: SourceFormat::CycloneDx15Json,
    }
}

fn arb_license() -> impl Strategy<Value = String> {
    prop_oneof![
        prop::sample::select(PERMISSIVE.to_vec()).prop_map(str::to_string),
        prop::sample::select(COPYLEFT.to_vec()).prop_map(str::to_string),
        "LicenseRef-[A-Za-z0-9.-]{1,12}",
        Just("NOASSERTION".to_string()),
        "\\PC{0,24}",
    ]
}

fn arb_component() -> impl Strategy<Value = Component> {
    (
        "[a-z][a-z0-9-]{0,15}",
        prop::collection::vec(arb_license(), 0..4),
    )
        .prop_map(|(name, licenses)| component(name, licenses))
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 1024, .. ProptestConfig::default() })]

    /// Issues stay attributable: every one names a component of the input,
    /// in input order, and no component yields more issues than licenses
    /// (or exactly one when it has none).
    #[test]
    fn issues_are_accounted_for(components in prop::collection::vec(arb_component(), 0..20)) {
        let issues = license::check(&components);
        let mut cursor = 0usize;
        for issue in &issues {
            let found = components[cursor..]
                .iter()
                .position(|c| c.name == issue.component_name);
            prop_assert!(found.is_some(), "issue for unknown or out-of-order component {}", issue.component_name);
            cursor += found.unwrap_or(0);
        }
        let bound: usize = components.iter().map(|c| c.licenses.len().max(1)).sum();
        prop_assert!(issues.len() <= bound);
    }

    #[test]
    fn missing_license_is_reported_once(name in "[a-z][a-z0-9-]{0,15}") {
        let issues = license::check(&[component(name, Vec::new())]);
        prop_assert_eq!(issues.len(), 1);
        prop_assert!(matches!(issues[0].issue_type, LicenseIssueType::MissingLicense));
    }

    #[test]
    fn permissive_and_custom_licenses_raise_nothing(
        licenses in prop::collection::vec(
            prop_oneof![
                prop::sample::select(PERMISSIVE.to_vec()).prop_map(str::to_string),
                "LicenseRef-[A-Za-z0-9.-]{1,12}",
            ],
            1..5,
        ),
    ) {
        prop_assert!(license::check(&[component("pkg".to_string(), licenses)]).is_empty());
    }

    /// Copyleft is caught inside an SPDX expression, on either side.
    #[test]
    fn copyleft_is_found_in_expressions(
        copyleft in prop::sample::select(COPYLEFT.to_vec()),
        permissive in prop::sample::select(PERMISSIVE.to_vec()),
        op in prop::sample::select(vec!["AND", "OR", "WITH"]),
        copyleft_first in any::<bool>(),
    ) {
        let expr = if copyleft_first {
            format!("{copyleft} {op} {permissive}")
        } else {
            format!("{permissive} {op} {copyleft}")
        };
        let issues = license::check(&[component("pkg".to_string(), vec![expr])]);
        prop_assert_eq!(issues.len(), 1);
        prop_assert!(matches!(issues[0].issue_type, LicenseIssueType::CopyleftDetected));
    }
}
