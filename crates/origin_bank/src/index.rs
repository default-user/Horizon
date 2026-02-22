//! SQLite index for the hypercrystal bank.
//!
//! The index stores all [`BankEntry`] items plus extracted headings for
//! fast substring search via `horizon query`.

use std::path::Path;

use denotum_types::{BankEntry, QueryResult};
use rusqlite::{params, Connection};

use crate::BankError;

/// Initialize (or open) the SQLite index at `db_path`.
pub fn open_index(db_path: impl AsRef<Path>) -> Result<Connection, BankError> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         PRAGMA synchronous=NORMAL;
         CREATE TABLE IF NOT EXISTS bank_entries (
             id          INTEGER PRIMARY KEY AUTOINCREMENT,
             path        TEXT NOT NULL UNIQUE,
             hash        TEXT NOT NULL,
             size_bytes  INTEGER NOT NULL,
             mime        TEXT NOT NULL,
             modified_at INTEGER NOT NULL,
             headings    TEXT NOT NULL DEFAULT ''
         );
         CREATE INDEX IF NOT EXISTS idx_path ON bank_entries(path);",
    )?;
    Ok(conn)
}

/// Rebuild the index from the given entries, replacing all existing data.
///
/// Headings are extracted from Markdown files (lines starting with `#`).
pub fn rebuild_index(
    db_path: impl AsRef<Path>,
    entries: &[BankEntry],
    origin_root: impl AsRef<Path>,
) -> Result<(), BankError> {
    let conn = open_index(db_path)?;

    conn.execute("DELETE FROM bank_entries", [])?;

    let mut stmt = conn.prepare(
        "INSERT INTO bank_entries (path, hash, size_bytes, mime, modified_at, headings)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;

    for entry in entries {
        let headings = extract_headings(origin_root.as_ref(), &entry.path, &entry.mime);
        stmt.execute(params![
            entry.path,
            entry.hash,
            entry.size_bytes as i64,
            entry.mime,
            entry.modified_at,
            headings,
        ])?;
    }

    tracing::info!("Index rebuilt with {} entries", entries.len());
    Ok(())
}

/// Query the index for entries matching `term` (case-insensitive substring).
pub fn query_index(
    db_path: impl AsRef<Path>,
    term: &str,
    limit: usize,
) -> Result<Vec<QueryResult>, BankError> {
    let conn = open_index(db_path)?;

    let pattern = format!("%{}%", term.to_lowercase());
    let mut stmt = conn.prepare(
        "SELECT path, hash, size_bytes, headings
         FROM bank_entries
         WHERE lower(path) LIKE ?1 OR lower(headings) LIKE ?1
         ORDER BY path ASC
         LIMIT ?2",
    )?;

    let results = stmt.query_map(params![pattern, limit as i64], |row| {
        let path: String = row.get(0)?;
        let hash: String = row.get(1)?;
        let size_bytes: i64 = row.get(2)?;
        let headings_raw: String = row.get(3)?;
        Ok((path, hash, size_bytes, headings_raw))
    })?;

    let mut out = Vec::new();
    for r in results {
        let (path, hash, size_bytes, headings_raw) = r?;
        let fragments: Vec<String> = headings_raw
            .split('\n')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        // Simple relevance: path match = 2.0, heading match = 1.0
        let tl = term.to_lowercase();
        let score = if path.to_lowercase().contains(&tl) {
            2.0
        } else {
            1.0
        };
        out.push(QueryResult {
            path,
            hash,
            size_bytes: size_bytes as u64,
            fragments,
            score,
        });
    }

    Ok(out)
}

/// Extract Markdown headings from a file as a newline-separated string.
fn extract_headings(root: &Path, rel_path: &str, mime: &str) -> String {
    if !mime.contains("markdown") && !rel_path.ends_with(".md") && !rel_path.ends_with(".markdown")
    {
        return String::new();
    }
    let full_path = root.join(rel_path);
    let Ok(content) = std::fs::read_to_string(&full_path) else {
        return String::new();
    };
    content
        .lines()
        .filter(|line| line.starts_with('#'))
        .map(|line| line.trim().to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn rebuild_and_query_index() {
        let dir = TempDir::new().unwrap();
        let db_path = dir.path().join("index.sqlite");
        let origin = dir.path().join("origin");
        fs::create_dir(&origin).unwrap();
        fs::write(origin.join("hello.md"), b"# Hello World\n\ncontent").unwrap();

        let entries = vec![BankEntry {
            path: "hello.md".into(),
            hash: "abc".into(),
            size_bytes: 23,
            mime: "text/markdown".into(),
            modified_at: 0,
        }];

        rebuild_index(&db_path, &entries, &origin).unwrap();

        let results = query_index(&db_path, "hello", 10).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].path, "hello.md");
        assert!(results[0].fragments.contains(&"# Hello World".to_string()));
    }

    #[test]
    fn query_returns_empty_for_no_match() {
        let dir = TempDir::new().unwrap();
        let db_path = dir.path().join("index.sqlite");
        let origin = dir.path().join("origin");
        fs::create_dir(&origin).unwrap();

        rebuild_index(&db_path, &[], &origin).unwrap();
        let results = query_index(&db_path, "nonexistent", 10).unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn query_respects_limit() {
        let dir = TempDir::new().unwrap();
        let db_path = dir.path().join("index.sqlite");
        let origin = dir.path().join("origin");
        fs::create_dir(&origin).unwrap();

        let entries: Vec<BankEntry> = (0..10)
            .map(|i| BankEntry {
                path: format!("file{i:02}.md"),
                hash: format!("hash{i}"),
                size_bytes: 10,
                mime: "text/markdown".into(),
                modified_at: 0,
            })
            .collect();

        rebuild_index(&db_path, &entries, &origin).unwrap();
        let results = query_index(&db_path, "file", 3).unwrap();
        assert_eq!(results.len(), 3);
    }
}
