//! `horizon run` — query + meso traversal + emit report.

use anyhow::Result;
use denotum_types::{HorizonConfig, MesoReport};
use horizon_meso::{build_registry, Pipeline, PipelineConfig};

use crate::query;

/// Run the full meso pipeline: query → dimension traversal → emit report.
///
/// Prints a JSON report followed by a human-readable summary.
pub fn run(cfg: &HorizonConfig, term: &str, _pipeline_name: &str) -> Result<MesoReport> {
    // Step 1: Query the bank
    let items = query::query(cfg, term)?;

    // Step 2: Build the meso pipeline
    let rules = build_registry();
    let pipeline = Pipeline::new(PipelineConfig {
        dimension_set: cfg.meso.dimension_set.clone(),
        rules,
    });

    // Step 3: Run traversal
    let report = pipeline.run(term, items);

    Ok(report)
}

/// Print a [`MesoReport`] as JSON + human-readable summary.
pub fn print_report(report: &MesoReport) {
    println!(
        "{}",
        serde_json::to_string_pretty(report).unwrap_or_else(|e| format!("{{\"error\": \"{e}\"}}"))
    );
    println!();
    println!("── Summary ──────────────────────────────────────────────────────");
    println!("{}", report.summary);
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use denotum_types::{CrystalConfig, MesoConfig, PathsConfig, QueryConfig};
    use tempfile::TempDir;

    fn make_cfg(origin: &Path, crystal: &Path) -> HorizonConfig {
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

    #[test]
    fn run_after_crystalize_emits_report() {
        let dir = TempDir::new().unwrap();
        let origin = dir.path().join("origin");
        let crystal = dir.path().join("crystal");
        std::fs::create_dir(&origin).unwrap();
        std::fs::write(origin.join("orga.md"), b"# Orga Spec\nDetails here.").unwrap();

        let cfg = make_cfg(&origin, &crystal);
        crate::crystalize(&cfg).unwrap();

        let report = run(&cfg, "orga", "default").unwrap();
        assert_eq!(report.item_count, 1);
        assert!(!report.summary.is_empty());
        // JSON roundtrip
        let json = serde_json::to_string(&report).unwrap();
        let back: MesoReport = serde_json::from_str(&json).unwrap();
        assert_eq!(back.query_term, "orga");
    }

    #[test]
    fn run_empty_result_when_no_match() {
        let dir = TempDir::new().unwrap();
        let origin = dir.path().join("origin");
        let crystal = dir.path().join("crystal");
        std::fs::create_dir(&origin).unwrap();
        std::fs::write(origin.join("alpha.md"), b"# Alpha").unwrap();

        let cfg = make_cfg(&origin, &crystal);
        crate::crystalize(&cfg).unwrap();

        let report = run(&cfg, "zzz_no_match", "default").unwrap();
        assert_eq!(report.item_count, 0);
        assert!(report.summary.contains("No items"));
    }
}
