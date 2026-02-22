//! Integration smoke test for the Horizon Runtime.
//!
//! Tests the full pipeline: crystalize → query → run, using a temp Origin bank.
//!
//! Run with: `cargo test --test smoke`

use std::fs;
use std::path::Path;

use denotum_types::{CrystalConfig, HorizonConfig, MesoConfig, PathsConfig, QueryConfig};
use tempfile::TempDir;

/// Build a test config pointing to temp directories.
fn make_test_config(origin: &Path, crystal: &Path) -> HorizonConfig {
    HorizonConfig {
        paths: PathsConfig {
            origin_root: origin.display().to_string(),
            hypercrystal_root: crystal.display().to_string(),
        },
        crystal: CrystalConfig {
            index_db: "index.sqlite".into(),
            manifest: "manifest.json".into(),
            merkle_root: "merkle_root.txt".into(),
            hash: "sha256".into(),
        },
        query: QueryConfig { default_limit: 50 },
        meso: MesoConfig {
            dimension_set: "Dimension52_v1".into(),
        },
    }
}

/// Populate a temp dir with a representative Origin bank.
fn populate_origin(origin: &Path) {
    fs::write(
        origin.join("README.md"),
        b"# Horizon\n\nThe Horizon Runtime is a production-grade knowledge bank.",
    )
    .unwrap();

    fs::create_dir_all(origin.join("concepts")).unwrap();
    fs::write(
        origin.join("concepts/hypercrystal.md"),
        b"# Hyper-Crystal\n\nA content-addressed knowledge bank node.",
    )
    .unwrap();
    fs::write(
        origin.join("concepts/orga.md"),
        b"# 52D Orga\n\nA structured traversal framework.",
    )
    .unwrap();

    fs::write(origin.join("spec.txt"), b"Horizon specification version 1.").unwrap();
}

/// Gate: doctor fails without origin.
#[test]
fn smoke_doctor_fails_without_origin() {
    let dir = TempDir::new().unwrap();
    let origin = dir.path().join("origin_missing");
    let crystal = dir.path().join("crystal");
    fs::create_dir(&crystal).unwrap();

    let cfg = make_test_config(&origin, &crystal);
    // Write a minimal config file
    let cfg_path = dir.path().join("horizon.toml");
    let toml = format!(
        "[paths]\norigin_root = \"{}\"\nhypercrystal_root = \"{}\"\n\
         [crystal]\nindex_db = \"index.sqlite\"\nmanifest = \"manifest.json\"\n\
         merkle_root = \"merkle_root.txt\"\nhash = \"sha256\"\n\
         [query]\ndefault_limit = 50\n\
         [meso]\ndimension_set = \"Dimension52_v1\"\n",
        cfg.paths.origin_root, cfg.paths.hypercrystal_root
    );
    fs::write(&cfg_path, toml).unwrap();

    let report = horizon_core::doctor::doctor(&cfg_path);
    assert!(report.has_errors(), "doctor should fail without origin");
}

/// Gate: crystalize creates all three outputs.
#[test]
fn smoke_crystalize_creates_outputs() {
    let dir = TempDir::new().unwrap();
    let origin = dir.path().join("origin");
    let crystal = dir.path().join("crystal");
    fs::create_dir(&origin).unwrap();
    populate_origin(&origin);

    let cfg = make_test_config(&origin, &crystal);
    horizon_core::crystalize::crystalize(&cfg).expect("crystalize should succeed");

    assert!(
        crystal.join("manifest.json").exists(),
        "manifest.json missing"
    );
    assert!(
        crystal.join("index.sqlite").exists(),
        "index.sqlite missing"
    );
    assert!(
        crystal.join("merkle_root.txt").exists(),
        "merkle_root.txt missing"
    );
}

/// Crystalize is deterministic (same Merkle root on two runs).
#[test]
fn smoke_crystalize_is_deterministic() {
    let dir = TempDir::new().unwrap();
    let origin = dir.path().join("origin");
    let crystal = dir.path().join("crystal");
    fs::create_dir(&origin).unwrap();
    populate_origin(&origin);

    let cfg = make_test_config(&origin, &crystal);

    horizon_core::crystalize::crystalize(&cfg).unwrap();
    let r1 = fs::read_to_string(crystal.join("merkle_root.txt")).unwrap();

    horizon_core::crystalize::crystalize(&cfg).unwrap();
    let r2 = fs::read_to_string(crystal.join("merkle_root.txt")).unwrap();

    assert_eq!(r1, r2, "Merkle root must be deterministic across runs");
    assert_eq!(r1.len(), 64, "Merkle root must be 64 hex chars");
}

/// Query returns deterministic results after crystalize.
#[test]
fn smoke_query_returns_deterministic_results() {
    let dir = TempDir::new().unwrap();
    let origin = dir.path().join("origin");
    let crystal = dir.path().join("crystal");
    fs::create_dir(&origin).unwrap();
    populate_origin(&origin);

    let cfg = make_test_config(&origin, &crystal);
    horizon_core::crystalize::crystalize(&cfg).unwrap();

    let r1 = horizon_core::query::query(&cfg, "horizon").unwrap();
    let r2 = horizon_core::query::query(&cfg, "horizon").unwrap();

    assert_eq!(
        r1.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
        r2.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
        "Query results must be deterministic"
    );
    // "horizon" appears in README.md
    assert!(
        !r1.is_empty(),
        "should find at least one result for 'horizon'"
    );
}

/// Run produces a valid JSON report with correct item count.
#[test]
fn smoke_run_emits_json_report() {
    let dir = TempDir::new().unwrap();
    let origin = dir.path().join("origin");
    let crystal = dir.path().join("crystal");
    fs::create_dir(&origin).unwrap();
    populate_origin(&origin);

    let cfg = make_test_config(&origin, &crystal);
    horizon_core::crystalize::crystalize(&cfg).unwrap();

    let report = horizon_core::run::run(&cfg, "hypercrystal", "default").unwrap();

    // Report is JSON-serializable
    let json = serde_json::to_string_pretty(&report).expect("report must serialize to JSON");
    let back: denotum_types::MesoReport =
        serde_json::from_str(&json).expect("report must deserialize");

    assert_eq!(back.query_term, "hypercrystal");
    assert_eq!(back.dimension_set, "Dimension52_v1");
    assert!(!back.summary.is_empty());
    // Each item has 53 dimension outcomes
    for item in &back.items {
        assert_eq!(
            item.dimension_outcomes.len(),
            53,
            "Each item must have 53 dimension outcomes"
        );
    }
}

/// Run with no matching term produces empty report.
#[test]
fn smoke_run_empty_when_no_match() {
    let dir = TempDir::new().unwrap();
    let origin = dir.path().join("origin");
    let crystal = dir.path().join("crystal");
    fs::create_dir(&origin).unwrap();
    populate_origin(&origin);

    let cfg = make_test_config(&origin, &crystal);
    horizon_core::crystalize::crystalize(&cfg).unwrap();

    let report = horizon_core::run::run(&cfg, "zzz_no_such_term_xyzzy", "default").unwrap();
    assert_eq!(report.item_count, 0);
    assert!(report.summary.contains("No items"));
}
