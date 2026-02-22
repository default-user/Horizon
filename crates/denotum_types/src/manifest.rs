//! Hypercrystal manifest types.
//!
//! A [`Manifest`] is the authoritative metadata record for a crystalized Origin bank.
//! It lists every file that was indexed, with its content hash, size, MIME guess,
//! and modification time.

use serde::{Deserialize, Serialize};

/// A single entry in the hypercrystal manifest.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BankEntry {
    /// Path relative to `origin_root`.
    pub path: String,
    /// Hex-encoded SHA-256 content hash.
    pub hash: String,
    /// File size in bytes.
    pub size_bytes: u64,
    /// MIME type guess based on file extension.
    pub mime: String,
    /// Last-modified timestamp (Unix seconds, UTC).
    pub modified_at: i64,
}

/// The hypercrystal manifest: a versioned, ordered collection of [`BankEntry`] items.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    /// Schema version for forward-compatibility checks.
    pub schema_version: u32,
    /// ISO 8601 timestamp of when this manifest was generated.
    pub generated_at: String,
    /// Merkle root (hex SHA-256) over all entry hashes (sorted by path).
    pub merkle_root: String,
    /// All indexed entries, sorted by `path` for determinism.
    pub entries: Vec<BankEntry>,
}

impl Manifest {
    /// Schema version this code produces.
    pub const CURRENT_SCHEMA_VERSION: u32 = 1;

    /// Return `true` if this manifest is compatible with the current schema version.
    pub fn is_compatible(&self) -> bool {
        self.schema_version == Self::CURRENT_SCHEMA_VERSION
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_roundtrips_json() {
        let m = Manifest {
            schema_version: 1,
            generated_at: "2026-02-22T00:00:00Z".into(),
            merkle_root: "abc123".into(),
            entries: vec![BankEntry {
                path: "README.md".into(),
                hash: "deadbeef".into(),
                size_bytes: 42,
                mime: "text/markdown".into(),
                modified_at: 1_700_000_000,
            }],
        };
        let json = serde_json::to_string(&m).expect("serialize");
        let back: Manifest = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.entries[0].path, "README.md");
        assert!(back.is_compatible());
    }

    #[test]
    fn incompatible_schema_detected() {
        let m = Manifest {
            schema_version: 99,
            generated_at: "2026-02-22T00:00:00Z".into(),
            merkle_root: "".into(),
            entries: vec![],
        };
        assert!(!m.is_compatible());
    }
}
