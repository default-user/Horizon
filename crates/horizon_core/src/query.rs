//! `horizon query` — query the origin bank index.

use std::path::Path;

use anyhow::Result;
use denotum_types::{HorizonConfig, QueryResult};
use origin_bank::index;

/// Query the bank index for entries matching `term`.
///
/// Returns results sorted by relevance (path match first).
pub fn query(cfg: &HorizonConfig, term: &str) -> Result<Vec<QueryResult>> {
    let db_path = Path::new(&cfg.paths.hypercrystal_root).join(&cfg.crystal.index_db);

    if !db_path.exists() {
        anyhow::bail!(
            "Index not found at `{}`. Run `horizon crystalize` first.",
            db_path.display()
        );
    }

    let results = index::query_index(&db_path, term, cfg.query.default_limit)?;
    Ok(results)
}

/// Print query results in a human-readable format.
pub fn print_results(results: &[QueryResult]) {
    if results.is_empty() {
        println!("No results found.");
        return;
    }
    println!("{} result(s):", results.len());
    println!("─────────────────────────────────────────");
    for (i, r) in results.iter().enumerate() {
        println!(
            "  [{:02}] {} (score: {:.1}, {} bytes)",
            i + 1,
            r.path,
            r.score,
            r.size_bytes
        );
        for frag in &r.fragments {
            println!("        {}", frag);
        }
    }
}

#[cfg(test)]
mod tests {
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
    fn query_fails_without_index() {
        let dir = TempDir::new().unwrap();
        let cfg = make_cfg(&dir.path().join("origin"), &dir.path().join("crystal"));
        let result = query(&cfg, "test");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("crystalize"));
    }

    #[test]
    fn query_after_crystalize_returns_results() {
        let dir = TempDir::new().unwrap();
        let origin = dir.path().join("origin");
        let crystal = dir.path().join("crystal");
        std::fs::create_dir(&origin).unwrap();
        std::fs::write(
            origin.join("horizon_spec.md"),
            b"# Horizon Specification\nContent.",
        )
        .unwrap();

        let cfg = make_cfg(&origin, &crystal);
        crate::crystalize(&cfg).unwrap();

        let results = query(&cfg, "horizon").unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].path.contains("horizon"));
    }
}
