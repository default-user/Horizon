//! Walk `kernel/origin/` and produce sorted [`BankEntry`] items.

use std::path::Path;
use std::time::UNIX_EPOCH;

use denotum_types::BankEntry;
use walkdir::WalkDir;

use crate::{hasher, BankError};

/// Scan the given `origin_root` directory recursively.
///
/// Returns all regular files as [`BankEntry`] items sorted by `path`.
/// Symlinks, directories, and hidden files (starting with `.`) are skipped.
pub fn scan_origin(origin_root: impl AsRef<Path>) -> Result<Vec<BankEntry>, BankError> {
    let root = origin_root.as_ref();
    let mut entries: Vec<BankEntry> = Vec::new();

    for entry in WalkDir::new(root).sort_by_file_name() {
        let entry = entry.map_err(|e| {
            let msg = e.to_string();
            BankError::Io(
                e.into_io_error()
                    .unwrap_or_else(|| std::io::Error::other(msg)),
            )
        })?;

        // Only regular files
        if !entry.file_type().is_file() {
            continue;
        }

        let path = entry.path();

        // Compute relative path first, then check for hidden components.
        // We only skip hidden entries within the bank root — not hidden parent dirs
        // (e.g. system temp dirs like /tmp/.tmp*).
        let relative = path
            .strip_prefix(root)
            .expect("walkdir path must be under root")
            .to_string_lossy()
            .replace('\\', "/"); // normalize on Windows

        // Skip hidden files/directories (relative path components starting with `.`)
        if relative.split('/').any(|c| c.starts_with('.')) {
            continue;
        }

        let data = std::fs::read(path)?;
        let hash = hasher::sha256_hex(&data);
        let size_bytes = data.len() as u64;

        let mime = mime_guess::from_path(path)
            .first_or_octet_stream()
            .to_string();

        let modified_at = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        entries.push(BankEntry {
            path: relative,
            hash,
            size_bytes,
            mime,
            modified_at,
        });
    }

    // Already sorted by walkdir sort_by_file_name, but enforce path sort for determinism
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn scan_empty_dir_returns_nothing() {
        let dir = TempDir::new().unwrap();
        let entries = scan_origin(dir.path()).unwrap();
        assert!(entries.is_empty());
    }

    #[test]
    fn scan_finds_files_with_correct_hashes() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("a.md"), b"# Alpha").unwrap();
        fs::write(dir.path().join("b.txt"), b"beta content").unwrap();

        let entries = scan_origin(dir.path()).unwrap();
        assert_eq!(entries.len(), 2);
        // Should be sorted by path
        assert_eq!(entries[0].path, "a.md");
        assert_eq!(entries[1].path, "b.txt");
        // Hashes should be non-empty and correct length (64 hex chars for sha256)
        assert_eq!(entries[0].hash.len(), 64);
    }

    #[test]
    fn scan_skips_hidden_files() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join(".hidden"), b"hidden").unwrap();
        fs::write(dir.path().join("visible.md"), b"visible").unwrap();

        let entries = scan_origin(dir.path()).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, "visible.md");
    }

    #[test]
    fn scan_is_deterministic() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("z.md"), b"zzz").unwrap();
        fs::write(dir.path().join("a.md"), b"aaa").unwrap();
        fs::write(dir.path().join("m.md"), b"mmm").unwrap();

        let e1 = scan_origin(dir.path()).unwrap();
        let e2 = scan_origin(dir.path()).unwrap();
        let paths1: Vec<&str> = e1.iter().map(|e| e.path.as_str()).collect();
        let paths2: Vec<&str> = e2.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths1, paths2);
        assert_eq!(paths1, vec!["a.md", "m.md", "z.md"]);
    }
}
