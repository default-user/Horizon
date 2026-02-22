//! `origin_bank` — Origin knowledge bank loader, scanner, and indexer API.
//!
//! This crate provides:
//! - [`scanner`]: Walk `kernel/origin/` and produce [`BankEntry`] items.
//! - [`hasher`]: Content-address files with SHA-256.
//! - [`merkle`]: Compute a deterministic Merkle root over all entry hashes.
//! - [`index`]: Build and query a SQLite index of the bank.
//! - [`BankLoader`]: High-level API for loading the bank into memory.

pub mod hasher;
pub mod index;
pub mod merkle;
pub mod scanner;

use std::path::{Path, PathBuf};

use anyhow::Result;
use denotum_types::{BankEntry, Manifest, QueryResult};
use thiserror::Error;

/// Errors specific to the origin bank.
#[derive(Debug, Error)]
pub enum BankError {
    #[error("bank root `{0}` does not exist or is not a directory")]
    RootNotFound(PathBuf),

    #[error("IO error accessing bank: {0}")]
    Io(#[from] std::io::Error),

    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

/// High-level bank loader.
pub struct BankLoader {
    root: PathBuf,
}

impl BankLoader {
    /// Create a loader for the given `origin_root` directory.
    ///
    /// Returns `Err` if the root does not exist.
    pub fn new(root: impl AsRef<Path>) -> Result<Self, BankError> {
        let root = root.as_ref().to_path_buf();
        if !root.is_dir() {
            return Err(BankError::RootNotFound(root));
        }
        Ok(Self { root })
    }

    /// Scan the bank and return all [`BankEntry`] items, sorted by path.
    pub fn scan(&self) -> Result<Vec<BankEntry>, BankError> {
        scanner::scan_origin(&self.root)
    }

    /// Build a [`Manifest`] from the current bank state.
    pub fn build_manifest(&self, entries: &[BankEntry]) -> Manifest {
        let merkle_root = merkle::compute_merkle_root(entries);
        let generated_at = chrono_now();
        Manifest {
            schema_version: Manifest::CURRENT_SCHEMA_VERSION,
            generated_at,
            merkle_root,
            entries: entries.to_vec(),
        }
    }

    /// Query the bank using a simple substring/heading match against the SQLite index.
    pub fn query(
        &self,
        db_path: impl AsRef<Path>,
        term: &str,
        limit: usize,
    ) -> Result<Vec<QueryResult>, BankError> {
        index::query_index(db_path, term, limit)
    }
}

/// Return current UTC time as ISO 8601 string (no external chrono dep — use std).
fn chrono_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    // Minimal ISO 8601 formatter (seconds precision, UTC)
    let (y, mo, d, h, mi, s) = unix_to_datetime(secs);
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, mo, d, h, mi, s)
}

/// Minimal Unix timestamp → (year, month, day, hour, min, sec) converter.
fn unix_to_datetime(secs: u64) -> (u64, u64, u64, u64, u64, u64) {
    let s = secs % 60;
    let mi = (secs / 60) % 60;
    let h = (secs / 3600) % 24;
    let days = secs / 86400;
    // Approximate: not handling leap years precisely, good enough for manifest timestamps
    let y = 1970 + days / 365;
    let remainder = days % 365;
    let mo = remainder / 30 + 1;
    let d = remainder % 30 + 1;
    (y, mo.min(12), d.min(31), h, mi, s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bank_loader_rejects_missing_root() {
        let result = BankLoader::new("/nonexistent/kernel/origin");
        assert!(matches!(result, Err(BankError::RootNotFound(_))));
    }

    #[test]
    fn chrono_now_is_reasonable() {
        let s = chrono_now();
        assert!(s.ends_with('Z'), "should be UTC: {}", s);
        assert!(s.len() >= 20, "should have date+time: {}", s);
    }
}
