//! `horizon crystalize` — build or update hypercrystal outputs deterministically.

use std::path::Path;

use anyhow::{Context, Result};
use denotum_types::HorizonConfig;
use origin_bank::{index, BankLoader};
use tracing::info;

/// Run the crystalize operation:
/// 1. Scan `kernel/origin/`.
/// 2. Build manifest (paths, hashes, sizes, mime, modified_at).
/// 3. Rebuild the SQLite index with headings extracted from Markdown.
/// 4. Compute and write the Merkle root.
///
/// All outputs go to `hypercrystal_root`. The directory is created if absent.
pub fn crystalize(cfg: &HorizonConfig) -> Result<()> {
    let origin_root = Path::new(&cfg.paths.origin_root);
    let crystal_root = Path::new(&cfg.paths.hypercrystal_root);

    // Ensure hypercrystal directory exists
    std::fs::create_dir_all(crystal_root).with_context(|| {
        format!(
            "Cannot create hypercrystal directory `{}`",
            crystal_root.display()
        )
    })?;

    info!("Scanning origin bank at `{}`...", origin_root.display());
    let loader = BankLoader::new(origin_root)
        .with_context(|| format!("Cannot open origin bank at `{}`", origin_root.display()))?;

    let entries = loader
        .scan()
        .with_context(|| "Failed to scan origin bank")?;

    info!("Scanned {} entries.", entries.len());

    // Build manifest
    let manifest = loader.build_manifest(&entries);
    let manifest_path = crystal_root.join(&cfg.crystal.manifest);
    let manifest_json =
        serde_json::to_string_pretty(&manifest).context("Failed to serialize manifest")?;
    std::fs::write(&manifest_path, &manifest_json)
        .with_context(|| format!("Cannot write manifest to `{}`", manifest_path.display()))?;
    info!("Manifest written to `{}`.", manifest_path.display());

    // Build SQLite index
    let db_path = crystal_root.join(&cfg.crystal.index_db);
    index::rebuild_index(&db_path, &entries, origin_root)
        .with_context(|| format!("Failed to rebuild index at `{}`", db_path.display()))?;
    info!("Index written to `{}`.", db_path.display());

    // Write Merkle root
    let merkle_path = crystal_root.join(&cfg.crystal.merkle_root);
    std::fs::write(&merkle_path, manifest.merkle_root.as_bytes())
        .with_context(|| format!("Cannot write Merkle root to `{}`", merkle_path.display()))?;
    info!("Merkle root written to `{}`.", merkle_path.display());

    println!(
        "Crystalized {} entries → manifest, index, merkle_root written to `{}`.",
        entries.len(),
        crystal_root.display()
    );
    println!("Merkle root: {}", manifest.merkle_root);

    Ok(())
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
    fn crystalize_creates_all_outputs() {
        let dir = TempDir::new().unwrap();
        let origin = dir.path().join("origin");
        let crystal = dir.path().join("hypercrystal");
        std::fs::create_dir(&origin).unwrap();
        std::fs::write(origin.join("README.md"), b"# Hello\nworld").unwrap();

        let cfg = make_cfg(&origin, &crystal);
        crystalize(&cfg).expect("crystalize should succeed");

        assert!(crystal.join("manifest.json").exists(), "manifest missing");
        assert!(crystal.join("index.sqlite").exists(), "index missing");
        assert!(
            crystal.join("merkle_root.txt").exists(),
            "merkle_root missing"
        );
    }

    #[test]
    fn crystalize_manifest_is_valid_json() {
        let dir = TempDir::new().unwrap();
        let origin = dir.path().join("origin");
        let crystal = dir.path().join("hypercrystal");
        std::fs::create_dir(&origin).unwrap();
        std::fs::write(origin.join("spec.md"), b"# Spec").unwrap();

        let cfg = make_cfg(&origin, &crystal);
        crystalize(&cfg).unwrap();

        let json = std::fs::read_to_string(crystal.join("manifest.json")).unwrap();
        let manifest: denotum_types::Manifest = serde_json::from_str(&json).expect("valid JSON");
        assert_eq!(manifest.entries.len(), 1);
        assert_eq!(manifest.entries[0].path, "spec.md");
    }

    #[test]
    fn crystalize_merkle_is_deterministic() {
        let dir = TempDir::new().unwrap();
        let origin = dir.path().join("origin");
        let crystal = dir.path().join("hypercrystal");
        std::fs::create_dir(&origin).unwrap();
        std::fs::write(origin.join("a.md"), b"alpha").unwrap();
        std::fs::write(origin.join("b.md"), b"beta").unwrap();

        let cfg = make_cfg(&origin, &crystal);
        crystalize(&cfg).unwrap();
        let r1 = std::fs::read_to_string(crystal.join("merkle_root.txt")).unwrap();

        // Run again — result must be identical
        crystalize(&cfg).unwrap();
        let r2 = std::fs::read_to_string(crystal.join("merkle_root.txt")).unwrap();

        assert_eq!(r1, r2, "Merkle root must be deterministic");
    }
}
