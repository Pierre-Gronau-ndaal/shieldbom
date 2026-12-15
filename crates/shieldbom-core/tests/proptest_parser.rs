//! Totality suite for the four SBOM parsers (skills/rust-proptest,
//! skills/rust-fuzzing).
//!
//! Drives the same `parser::fuzz_drive` bodies the four fuzz engines run
//! (cargo-fuzz, honggfuzz, AFL++, test-fuzz), from the fast `cargo test`
//! gate, where proptest shrinks a failure to a minimal input. Each body
//! panics on a broken invariant (a path-traversal name surviving the
//! parser), so "never panics" here means "never accepts unsafe output".

use proptest::prelude::*;
use shieldbom_core::parser::fuzz_drive;

/// Component names an attacker would try: traversal in every spelling.
fn arb_hostile_name() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-z]{1,8}",
        "(\\.\\./|\\.\\.\\\\|/|\\\\|\\.){1,6}[a-z]{0,6}",
        "[a-z]{0,4}(\\.\\./|\\.\\.\\\\){1,4}[a-z]{0,4}",
        "\\PC{0,16}",
    ]
}

fn json_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string())
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 512, .. ProptestConfig::default() })]

    #[test]
    fn cyclonedx_json_is_total(data in prop::collection::vec(any::<u8>(), 0..512)) {
        fuzz_drive::cyclonedx_json(&data);
    }

    #[test]
    fn cyclonedx_xml_is_total(data in prop::collection::vec(any::<u8>(), 0..512)) {
        fuzz_drive::cyclonedx_xml(&data);
    }

    #[test]
    fn spdx_json_is_total(data in prop::collection::vec(any::<u8>(), 0..512)) {
        fuzz_drive::spdx_json(&data);
    }

    #[test]
    fn spdx_tag_value_is_total(data in prop::collection::vec(any::<u8>(), 0..512)) {
        fuzz_drive::spdx_tag_value(&data);
    }

    /// Well-formed documents with hostile names: random bytes rarely reach
    /// the name handling, so these do.
    #[test]
    fn hostile_names_never_survive_cyclonedx_json(name in arb_hostile_name()) {
        let doc = format!(
            r#"{{"bomFormat":"CycloneDX","specVersion":"1.5","version":1,"components":[{{"type":"library","name":{},"version":"1.0"}}]}}"#,
            json_string(&name)
        );
        fuzz_drive::cyclonedx_json(doc.as_bytes());
    }

    #[test]
    fn hostile_names_never_survive_cyclonedx_xml(name in arb_hostile_name()) {
        let doc = format!(
            r#"<?xml version="1.0"?><bom xmlns="http://cyclonedx.org/schema/bom/1.5" version="1"><components><component type="library"><name>{}</name><version>1.0</version></component></components></bom>"#,
            xml_escape(&name)
        );
        fuzz_drive::cyclonedx_xml(doc.as_bytes());
    }

    #[test]
    fn hostile_names_never_survive_spdx_json(name in arb_hostile_name()) {
        let doc = format!(
            r#"{{"spdxVersion":"SPDX-2.3","packages":[{{"SPDXID":"SPDXRef-a","name":{},"versionInfo":"1.0"}}]}}"#,
            json_string(&name)
        );
        fuzz_drive::spdx_json(doc.as_bytes());
    }

    #[test]
    fn hostile_names_never_survive_spdx_tag_value(name in "[^\\r\\n]{0,24}") {
        let doc = format!("SPDXVersion: SPDX-2.3\nPackageName: {name}\nPackageVersion: 1.0\n");
        fuzz_drive::spdx_tag_value(doc.as_bytes());
    }
}
