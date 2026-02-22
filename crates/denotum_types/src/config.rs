//! `horizon.toml` configuration types.
//!
//! The config is **closed-world**: unknown fields are hard errors.
//! Missing fields are hard errors. No defaults beyond what is explicitly specified.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors that can arise when validating a [`HorizonConfig`].
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("missing required field: {0}")]
    MissingField(&'static str),

    #[error("invalid value for field `{field}`: {reason}")]
    InvalidValue { field: &'static str, reason: String },

    #[error("hash algorithm `{0}` is not supported; use `sha256`")]
    UnsupportedHash(String),
}

/// Top-level configuration loaded from `horizon.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HorizonConfig {
    pub paths: PathsConfig,
    pub crystal: CrystalConfig,
    pub query: QueryConfig,
    pub meso: MesoConfig,
}

/// Filesystem path configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PathsConfig {
    /// Root of the absorbed Origin knowledge bank.
    pub origin_root: String,
    /// Root where hypercrystal outputs are written.
    pub hypercrystal_root: String,
}

/// Hypercrystal output configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrystalConfig {
    /// Filename for the SQLite index (relative to `hypercrystal_root`).
    pub index_db: String,
    /// Filename for the JSON manifest (relative to `hypercrystal_root`).
    pub manifest: String,
    /// Filename for the Merkle root text file (relative to `hypercrystal_root`).
    pub merkle_root: String,
    /// Hash algorithm to use. Currently only `"sha256"` is supported.
    pub hash: String,
}

/// Query configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QueryConfig {
    /// Maximum number of results returned by a query.
    pub default_limit: usize,
}

/// Meso layer configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MesoConfig {
    /// Name of the dimension set to use (must match a registered set in `horizon_meso`).
    pub dimension_set: String,
}

impl HorizonConfig {
    /// Validate configuration invariants beyond what serde enforces.
    ///
    /// Returns `Ok(())` if valid, or the first [`ConfigError`] found.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.paths.origin_root.is_empty() {
            return Err(ConfigError::MissingField("paths.origin_root"));
        }
        if self.paths.hypercrystal_root.is_empty() {
            return Err(ConfigError::MissingField("paths.hypercrystal_root"));
        }
        if self.crystal.index_db.is_empty() {
            return Err(ConfigError::MissingField("crystal.index_db"));
        }
        if self.crystal.manifest.is_empty() {
            return Err(ConfigError::MissingField("crystal.manifest"));
        }
        if self.crystal.merkle_root.is_empty() {
            return Err(ConfigError::MissingField("crystal.merkle_root"));
        }
        if self.crystal.hash != "sha256" {
            return Err(ConfigError::UnsupportedHash(self.crystal.hash.clone()));
        }
        if self.query.default_limit == 0 {
            return Err(ConfigError::InvalidValue {
                field: "query.default_limit",
                reason: "must be > 0".into(),
            });
        }
        if self.meso.dimension_set.is_empty() {
            return Err(ConfigError::MissingField("meso.dimension_set"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_config() -> HorizonConfig {
        HorizonConfig {
            paths: PathsConfig {
                origin_root: "kernel/origin".into(),
                hypercrystal_root: "kernel/hypercrystal".into(),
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
    fn valid_config_passes_validation() {
        assert!(valid_config().validate().is_ok());
    }

    #[test]
    fn unsupported_hash_fails() {
        let mut cfg = valid_config();
        cfg.crystal.hash = "md5".into();
        assert!(matches!(
            cfg.validate(),
            Err(ConfigError::UnsupportedHash(_))
        ));
    }

    #[test]
    fn zero_limit_fails() {
        let mut cfg = valid_config();
        cfg.query.default_limit = 0;
        assert!(matches!(
            cfg.validate(),
            Err(ConfigError::InvalidValue {
                field: "query.default_limit",
                ..
            })
        ));
    }

    #[test]
    fn deny_unknown_fields_in_toml() {
        let bad_toml = r#"
[paths]
origin_root = "kernel/origin"
hypercrystal_root = "kernel/hypercrystal"
unknown_field = "should fail"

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
        let result: Result<HorizonConfig, _> = toml::from_str(bad_toml);
        assert!(result.is_err(), "unknown fields must be rejected");
    }
}
