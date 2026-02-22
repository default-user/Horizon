//! Diamond Denotum governance gates.
//!
//! Each gate maps to a specific exit code on failure:
//! - `CONFIG_PRESENT` → exit 2
//! - `ORIGIN_PRESENT` → exit 3
//! - `SCHEMA_VALID` → exit 4

use std::path::Path;

use thiserror::Error;

/// A governance gate identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    /// `horizon.toml` must be present and valid.
    ConfigPresent,
    /// `kernel/origin` must be present and readable.
    OriginPresent,
    /// All manifests must validate against `denotum_types` schema.
    SchemaValid,
}

impl Gate {
    /// The canonical gate ID string (used in diagnostics).
    pub fn id(self) -> &'static str {
        match self {
            Gate::ConfigPresent => "CONFIG_PRESENT",
            Gate::OriginPresent => "ORIGIN_PRESENT",
            Gate::SchemaValid => "SCHEMA_VALID",
        }
    }

    /// The process exit code to use when this gate fails.
    pub fn exit_code(self) -> i32 {
        match self {
            Gate::ConfigPresent => 2,
            Gate::OriginPresent => 3,
            Gate::SchemaValid => 4,
        }
    }
}

/// A gate violation: which gate failed and why.
#[derive(Debug)]
pub struct GateViolation {
    pub gate: Gate,
    pub reason: String,
}

impl GateViolation {
    pub fn new(gate: Gate, reason: impl Into<String>) -> Self {
        Self {
            gate,
            reason: reason.into(),
        }
    }
}

/// Error type for gate failures.
#[derive(Debug, Error)]
pub enum GateError {
    #[error("[GATE:{id}] {reason} (exit code: {exit_code})")]
    Failed {
        id: &'static str,
        reason: String,
        exit_code: i32,
    },
}

impl GateError {
    pub fn from_violation(v: GateViolation) -> Self {
        GateError::Failed {
            id: v.gate.id(),
            reason: v.reason,
            exit_code: v.gate.exit_code(),
        }
    }

    /// The recommended process exit code.
    pub fn exit_code(&self) -> i32 {
        match self {
            GateError::Failed { exit_code, .. } => *exit_code,
        }
    }
}

/// Run all startup gates given a config path and resolved origin root.
///
/// Returns the first violation as an error (fail-closed: first gate failure stops evaluation).
pub fn run_startup_gates(
    config_path: impl AsRef<Path>,
    origin_root: impl AsRef<Path>,
) -> Result<(), GateError> {
    check_config_present(config_path)?;
    check_origin_present(origin_root)?;
    Ok(())
}

/// Gate: CONFIG_PRESENT — config file must exist and be a regular file.
pub fn check_config_present(config_path: impl AsRef<Path>) -> Result<(), GateError> {
    let p = config_path.as_ref();
    if !p.exists() {
        return Err(GateError::from_violation(GateViolation::new(
            Gate::ConfigPresent,
            format!(
                "config file not found at `{}`; create it or set HORIZON_CONFIG_PATH",
                p.display()
            ),
        )));
    }
    if !p.is_file() {
        return Err(GateError::from_violation(GateViolation::new(
            Gate::ConfigPresent,
            format!("`{}` exists but is not a regular file", p.display()),
        )));
    }
    tracing::debug!(
        "Gate {} passed: config at `{}`",
        Gate::ConfigPresent.id(),
        p.display()
    );
    Ok(())
}

/// Gate: ORIGIN_PRESENT — `kernel/origin` must exist and be a directory.
pub fn check_origin_present(origin_root: impl AsRef<Path>) -> Result<(), GateError> {
    let p = origin_root.as_ref();
    if !p.exists() {
        return Err(GateError::from_violation(GateViolation::new(
            Gate::OriginPresent,
            format!(
                "Origin kernel bank not found at `{}`; run: git subtree add --prefix kernel/origin <ORIGIN_REMOTE> main --squash",
                p.display()
            ),
        )));
    }
    if !p.is_dir() {
        return Err(GateError::from_violation(GateViolation::new(
            Gate::OriginPresent,
            format!("`{}` exists but is not a directory", p.display()),
        )));
    }
    // Require at least one readable entry
    let mut entries = std::fs::read_dir(p).map_err(|e| {
        GateError::from_violation(GateViolation::new(
            Gate::OriginPresent,
            format!("Cannot read origin directory `{}`: {}", p.display(), e),
        ))
    })?;
    if entries.next().is_none() {
        return Err(GateError::from_violation(GateViolation::new(
            Gate::OriginPresent,
            format!(
                "Origin directory `{}` is empty; it must contain bank content",
                p.display()
            ),
        )));
    }
    tracing::debug!(
        "Gate {} passed: origin at `{}`",
        Gate::OriginPresent.id(),
        p.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::{NamedTempFile, TempDir};

    #[test]
    fn config_present_passes_for_existing_file() {
        let f = NamedTempFile::new().unwrap();
        assert!(check_config_present(f.path()).is_ok());
    }

    #[test]
    fn config_present_fails_for_missing_file() {
        let result = check_config_present("/nonexistent/horizon.toml");
        assert!(matches!(
            result,
            Err(GateError::Failed { exit_code: 2, .. })
        ));
    }

    #[test]
    fn origin_present_passes_for_populated_dir() {
        let dir = TempDir::new().unwrap();
        // Create at least one file
        let mut f = std::fs::File::create(dir.path().join("bank.md")).unwrap();
        writeln!(f, "# Bank").unwrap();
        assert!(check_origin_present(dir.path()).is_ok());
    }

    #[test]
    fn origin_present_fails_for_missing_dir() {
        let result = check_origin_present("/nonexistent/kernel/origin");
        assert!(matches!(
            result,
            Err(GateError::Failed { exit_code: 3, .. })
        ));
    }

    #[test]
    fn origin_present_fails_for_empty_dir() {
        let dir = TempDir::new().unwrap();
        let result = check_origin_present(dir.path());
        assert!(matches!(
            result,
            Err(GateError::Failed { exit_code: 3, .. })
        ));
    }

    #[test]
    fn gate_exit_codes_are_correct() {
        assert_eq!(Gate::ConfigPresent.exit_code(), 2);
        assert_eq!(Gate::OriginPresent.exit_code(), 3);
        assert_eq!(Gate::SchemaValid.exit_code(), 4);
    }
}
