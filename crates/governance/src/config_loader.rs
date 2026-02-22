//! Load and validate `horizon.toml`.

use std::path::Path;

use anyhow::Context;
use denotum_types::HorizonConfig;
use thiserror::Error;

/// Error returned when config loading fails.
#[derive(Debug, Error)]
pub enum LoadError {
    #[error("config file not found at `{path}`: {source}")]
    NotFound {
        path: String,
        source: std::io::Error,
    },
    #[error("config file could not be read at `{path}`: {source}")]
    ReadError {
        path: String,
        source: std::io::Error,
    },
    #[error("config parse error in `{path}`: {source}")]
    ParseError {
        path: String,
        source: toml::de::Error,
    },
    #[error("config validation failed: {0}")]
    ValidationError(#[from] denotum_types::config::ConfigError),
}

/// Load and validate config from the given path.
///
/// Returns `Err(LoadError)` for any failure — caller must treat this as fatal.
pub fn load_config(path: impl AsRef<Path>) -> Result<HorizonConfig, LoadError> {
    let path = path.as_ref();
    let path_str = path.display().to_string();

    let raw = std::fs::read_to_string(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            LoadError::NotFound {
                path: path_str.clone(),
                source: e,
            }
        } else {
            LoadError::ReadError {
                path: path_str.clone(),
                source: e,
            }
        }
    })?;

    let cfg: HorizonConfig = toml::from_str(&raw).map_err(|e| LoadError::ParseError {
        path: path_str.clone(),
        source: e,
    })?;

    cfg.validate().context("config validation").map_err(|_| {
        LoadError::ValidationError(
            // Re-run to capture the typed error
            cfg.validate().unwrap_err(),
        )
    })?;

    tracing::info!("Config loaded from `{}`", path_str);
    Ok(cfg)
}

/// Locate `horizon.toml`: check env var `HORIZON_CONFIG_PATH`, then current dir.
pub fn find_config_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("HORIZON_CONFIG_PATH") {
        return std::path::PathBuf::from(p);
    }
    std::path::PathBuf::from("horizon.toml")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    const VALID_TOML: &str = r#"
[paths]
origin_root = "kernel/origin"
hypercrystal_root = "kernel/hypercrystal"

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
    fn load_valid_config() {
        let mut f = NamedTempFile::new().unwrap();
        f.write_all(VALID_TOML.as_bytes()).unwrap();
        let cfg = load_config(f.path()).expect("should load");
        assert_eq!(cfg.paths.origin_root, "kernel/origin");
    }

    #[test]
    fn missing_file_returns_not_found() {
        let result = load_config("/nonexistent/horizon.toml");
        assert!(matches!(result, Err(LoadError::NotFound { .. })));
    }

    #[test]
    fn invalid_hash_fails_validation() {
        let bad = VALID_TOML.replace("sha256", "md5");
        let mut f = NamedTempFile::new().unwrap();
        f.write_all(bad.as_bytes()).unwrap();
        let result = load_config(f.path());
        assert!(matches!(result, Err(LoadError::ValidationError(_))));
    }
}
