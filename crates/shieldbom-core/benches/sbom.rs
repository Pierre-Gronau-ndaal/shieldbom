//! Wall-clock benchmarks for the hot paths of a scan (skills/rust-criterion).
//!
//! Inputs are built from the bundled example SBOMs
//! (`examples/smart-gateway-firmware.*.json`): their component list is
//! repeated, with unique names, up to each size. Building the files happens
//! once per size, outside the timed region.
//!
//! These numbers are for deciding whether an optimization worked, on one
//! quiet machine, against a saved baseline:
//!
//! ```text
//! cargo bench -p shieldbom-core --bench sbom -- --save-baseline before
//! # change the code
//! cargo bench -p shieldbom-core --bench sbom -- --baseline before
//! ```
//!
//! They must not gate merges: a shared CI runner is too noisy for wall-clock
//! comparisons.

use std::hint::black_box;
use std::path::{Path, PathBuf};

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use serde_json::Value;
use shieldbom_core::license;
use shieldbom_core::models::{Component, ParsedSbom};
use shieldbom_core::parser::parse_sbom;
use shieldbom_core::version::{SemVer, VersionRange};
use tempfile::TempDir;

/// Component counts: a small device, a typical firmware image, a large
/// Linux-based image, and a container-sized SBOM.
const SIZES: [usize; 4] = [10, 100, 1_000, 10_000];

fn example(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Repeat the entries of `doc[key]` until there are `count`, renaming each
/// copy so that every component stays distinct. `rename` gets the entry and
/// the copy number.
fn scale(mut doc: Value, key: &str, count: usize, rename: impl Fn(&mut Value, usize)) -> Value {
    let template = doc[key]
        .as_array()
        .unwrap_or_else(|| panic!("example has no `{key}` array"))
        .clone();
    let scaled: Vec<Value> = (0..count)
        .map(|i| {
            let mut entry = template[i % template.len()].clone();
            rename(&mut entry, i);
            entry
        })
        .collect();
    doc[key] = Value::Array(scaled);
    doc
}

fn suffix_name(entry: &mut Value, i: usize) {
    if let Some(name) = entry["name"].as_str() {
        entry["name"] = Value::String(format!("{name}-{i}"));
    }
}

fn cyclonedx_json(count: usize) -> Value {
    scale(
        example("smart-gateway-firmware.cdx.json"),
        "components",
        count,
        |e, i| {
            suffix_name(e, i);
            if let Some(r) = e["bom-ref"].as_str() {
                e["bom-ref"] = Value::String(format!("{r}-{i}"));
            }
        },
    )
}

fn spdx_json(count: usize) -> Value {
    let doc = scale(
        example("smart-gateway-firmware.spdx.json"),
        "packages",
        count,
        |e, i| {
            suffix_name(e, i);
            if let Some(id) = e["SPDXID"].as_str() {
                e["SPDXID"] = Value::String(format!("{id}-{i}"));
            }
        },
    );
    // Relationships point at the original SPDX IDs; they are not what is
    // measured, and stale ones would only add noise.
    let mut doc = doc;
    if let Some(obj) = doc.as_object_mut() {
        obj.remove("relationships");
    }
    doc
}

fn write(dir: &TempDir, file: &str, doc: &Value) -> PathBuf {
    let path = dir.path().join(file);
    std::fs::write(&path, serde_json::to_vec(doc).expect("serialize")).expect("write input");
    path
}

fn parsed(path: &Path) -> ParsedSbom {
    parse_sbom(path).unwrap_or_else(|e| panic!("{}: {e:#}", path.display()))
}

fn bench_parse(c: &mut Criterion) {
    let dir = TempDir::new().expect("temp dir");
    let mut group = c.benchmark_group("parse_sbom");
    for &size in &SIZES {
        let cdx = write(&dir, &format!("bom-{size}.cdx.json"), &cyclonedx_json(size));
        let spdx = write(&dir, &format!("bom-{size}.spdx.json"), &spdx_json(size));
        // A benchmark of a parse that silently drops components measures
        // nothing: check the count once, before timing.
        assert_eq!(parsed(&cdx).components.len(), size, "CycloneDX input");
        assert_eq!(parsed(&spdx).components.len(), size, "SPDX input");

        group.throughput(Throughput::Elements(size as u64));
        group.bench_with_input(BenchmarkId::new("cyclonedx_json", size), &cdx, |b, path| {
            b.iter(|| parse_sbom(black_box(path)).expect("parse"));
        });
        group.bench_with_input(BenchmarkId::new("spdx_json", size), &spdx, |b, path| {
            b.iter(|| parse_sbom(black_box(path)).expect("parse"));
        });
    }
    group.finish();
}

/// Version strings as they appear in embedded SBOMs: plain semver, OpenSSL
/// letter releases, a `v` prefix, two-part versions and a pre-release.
const VERSIONS: [&str; 8] = [
    "3.0.8",
    "1.0.1f",
    "1.0.1g",
    "1.1.1k",
    "v2.4.57",
    "1.2",
    "7.88.1",
    "2.0.0-rc1",
];

fn bench_version(c: &mut Criterion) {
    let mut group = c.benchmark_group("version");
    group.throughput(Throughput::Elements(VERSIONS.len() as u64));
    group.bench_function("semver_parse", |b| {
        b.iter(|| {
            for v in VERSIONS {
                black_box(SemVer::parse(black_box(v)));
            }
        });
    });

    // Heartbleed (>= 1.0.1, < 1.0.1g) and an open-ended range, checked
    // against every version above.
    let ranges = [
        VersionRange::from_nvd(Some("1.0.1"), None, None, Some("1.0.1g")),
        VersionRange::from_nvd(None, Some("3.0.0"), None, None),
    ];
    let versions: Vec<SemVer> = VERSIONS.iter().filter_map(|v| SemVer::parse(v)).collect();
    group.throughput(Throughput::Elements((ranges.len() * versions.len()) as u64));
    group.bench_function("range_contains", |b| {
        b.iter(|| {
            for range in &ranges {
                for v in &versions {
                    black_box(range.contains(black_box(v)));
                }
            }
        });
    });
    group.finish();
}

fn bench_license(c: &mut Criterion) {
    let dir = TempDir::new().expect("temp dir");
    let mut group = c.benchmark_group("license_check");
    for &size in &SIZES {
        let path = write(&dir, &format!("bom-{size}.cdx.json"), &cyclonedx_json(size));
        let components: Vec<Component> = parsed(&path).components;
        group.throughput(Throughput::Elements(size as u64));
        group.bench_with_input(
            BenchmarkId::from_parameter(size),
            &components,
            |b, comps| {
                b.iter(|| license::check(black_box(comps)));
            },
        );
    }
    group.finish();
}

criterion_group!(benches, bench_parse, bench_version, bench_license);
criterion_main!(benches);
