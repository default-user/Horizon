//! `horizon doctor` — validate the environment and print actionable errors.

use std::path::Path;

use denotum_types::HorizonConfig;
use governance::gates;

/// Status of a single doctor check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DoctorStatus {
    Ok,
    Warning(String),
    Error(String),
}

impl DoctorStatus {
    pub fn is_ok(&self) -> bool {
        matches!(self, DoctorStatus::Ok)
    }

    pub fn symbol(&self) -> &'static str {
        match self {
            DoctorStatus::Ok => "✓",
            DoctorStatus::Warning(_) => "⚠",
            DoctorStatus::Error(_) => "✗",
        }
    }
}

/// A single doctor check item.
#[derive(Debug, Clone)]
pub struct DoctorCheck {
    pub name: &'static str,
    pub status: DoctorStatus,
}

impl DoctorCheck {
    pub fn ok(name: &'static str) -> Self {
        Self {
            name,
            status: DoctorStatus::Ok,
        }
    }

    pub fn warn(name: &'static str, msg: impl Into<String>) -> Self {
        Self {
            name,
            status: DoctorStatus::Warning(msg.into()),
        }
    }

    pub fn error(name: &'static str, msg: impl Into<String>) -> Self {
        Self {
            name,
            status: DoctorStatus::Error(msg.into()),
        }
    }
}

/// Full doctor report.
#[derive(Debug)]
pub struct DoctorReport {
    pub checks: Vec<DoctorCheck>,
}

impl DoctorReport {
    /// Returns `true` if all checks passed with no errors.
    pub fn is_healthy(&self) -> bool {
        self.checks.iter().all(|c| c.status.is_ok())
    }

    /// Returns `true` if any check is in error state.
    pub fn has_errors(&self) -> bool {
        self.checks
            .iter()
            .any(|c| matches!(c.status, DoctorStatus::Error(_)))
    }

    /// Print the report to stdout.
    pub fn print(&self) {
        println!("Horizon Doctor Report");
        println!("─────────────────────");
        for check in &self.checks {
            match &check.status {
                DoctorStatus::Ok => println!("  {} {}", check.status.symbol(), check.name),
                DoctorStatus::Warning(msg) => {
                    println!("  {} {} — {}", check.status.symbol(), check.name, msg)
                }
                DoctorStatus::Error(msg) => {
                    println!("  {} {} — {}", check.status.symbol(), check.name, msg)
                }
            }
        }
        println!();
        if self.is_healthy() {
            println!("All checks passed. Horizon Runtime is healthy.");
        } else {
            println!("One or more checks failed. Fix the errors above before running Horizon.");
        }
    }
}

/// Run the doctor command.
///
/// `config_path` is the path to `horizon.toml`.
/// If config is valid, also checks origin and hypercrystal outputs.
pub fn doctor(config_path: impl AsRef<Path>) -> DoctorReport {
    let config_path = config_path.as_ref();
    let mut checks: Vec<DoctorCheck> = Vec::new();

    // Check 1: Config file present
    match gates::check_config_present(config_path) {
        Ok(()) => {}
        Err(e) => {
            checks.push(DoctorCheck::error("CONFIG_PRESENT", e.to_string()));
            return DoctorReport { checks };
        }
    }

    // Check 2: Config parseable and valid
    let cfg = match governance::load_config(config_path) {
        Ok(c) => {
            checks.push(DoctorCheck::ok("CONFIG_VALID"));
            c
        }
        Err(e) => {
            checks.push(DoctorCheck::error("CONFIG_VALID", e.to_string()));
            return DoctorReport { checks };
        }
    };

    // Check 3: Origin present
    match gates::check_origin_present(&cfg.paths.origin_root) {
        Ok(()) => checks.push(DoctorCheck::ok("ORIGIN_PRESENT")),
        Err(e) => checks.push(DoctorCheck::error("ORIGIN_PRESENT", e.to_string())),
    }

    // Check 4: Hypercrystal outputs present
    checks.extend(check_hypercrystal_outputs(&cfg));

    DoctorReport { checks }
}

fn check_hypercrystal_outputs(cfg: &HorizonConfig) -> Vec<DoctorCheck> {
    let root = Path::new(&cfg.paths.hypercrystal_root);
    let manifest_path = root.join(&cfg.crystal.manifest);
    let index_path = root.join(&cfg.crystal.index_db);
    let merkle_path = root.join(&cfg.crystal.merkle_root);

    vec![
        if manifest_path.exists() {
            DoctorCheck::ok("HYPERCRYSTAL_MANIFEST")
        } else {
            DoctorCheck::warn(
                "HYPERCRYSTAL_MANIFEST",
                format!(
                    "`{}` not found — run `horizon crystalize`",
                    manifest_path.display()
                ),
            )
        },
        if index_path.exists() {
            DoctorCheck::ok("HYPERCRYSTAL_INDEX")
        } else {
            DoctorCheck::warn(
                "HYPERCRYSTAL_INDEX",
                format!(
                    "`{}` not found — run `horizon crystalize`",
                    index_path.display()
                ),
            )
        },
        if merkle_path.exists() {
            DoctorCheck::ok("HYPERCRYSTAL_MERKLE")
        } else {
            DoctorCheck::warn(
                "HYPERCRYSTAL_MERKLE",
                format!(
                    "`{}` not found — run `horizon crystalize`",
                    merkle_path.display()
                ),
            )
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::{NamedTempFile, TempDir};

    const VALID_TOML_TEMPLATE: &str = r#"
[paths]
origin_root = "{origin_root}"
hypercrystal_root = "{hypercrystal_root}"

[crystal]
index_db = "index.sqlite"
manifest = "manifest.json"
merkle_root = "merkle_root.txt"
hash = "sha256"

[query]
default_limit = 50

[meso]
dimension_set = "Dimension52_v1"
"#;

    #[test]
    fn doctor_fails_without_config() {
        let report = doctor("/nonexistent/horizon.toml");
        assert!(report.has_errors());
    }

    #[test]
    fn doctor_fails_without_origin() {
        let dir = TempDir::new().unwrap();
        let origin = dir.path().join("origin_missing");
        let crystal = dir.path().join("hypercrystal");
        std::fs::create_dir(&crystal).unwrap();

        let toml = VALID_TOML_TEMPLATE
            .replace("{origin_root}", &origin.display().to_string())
            .replace("{hypercrystal_root}", &crystal.display().to_string());

        let mut f = NamedTempFile::new().unwrap();
        f.write_all(toml.as_bytes()).unwrap();

        let report = doctor(f.path());
        assert!(report.has_errors());
        let errors: Vec<_> = report
            .checks
            .iter()
            .filter(|c| matches!(c.status, DoctorStatus::Error(_)))
            .collect();
        assert!(errors.iter().any(|c| c.name == "ORIGIN_PRESENT"));
    }

    #[test]
    fn doctor_warns_about_missing_hypercrystal_outputs() {
        let dir = TempDir::new().unwrap();
        let origin = dir.path().join("origin");
        let crystal = dir.path().join("hypercrystal");
        std::fs::create_dir(&origin).unwrap();
        std::fs::create_dir(&crystal).unwrap();
        // Populate origin with one file
        std::fs::write(origin.join("bank.md"), b"# Bank").unwrap();

        let toml = VALID_TOML_TEMPLATE
            .replace("{origin_root}", &origin.display().to_string())
            .replace("{hypercrystal_root}", &crystal.display().to_string());

        let mut f = NamedTempFile::new().unwrap();
        f.write_all(toml.as_bytes()).unwrap();

        let report = doctor(f.path());
        // No errors, but warnings about missing crystal outputs
        assert!(!report.has_errors());
        let warnings: Vec<_> = report
            .checks
            .iter()
            .filter(|c| matches!(c.status, DoctorStatus::Warning(_)))
            .collect();
        assert!(
            !warnings.is_empty(),
            "should warn about missing crystalize outputs"
        );
    }
}
