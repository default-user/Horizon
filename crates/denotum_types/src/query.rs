//! Query result types.

use serde::{Deserialize, Serialize};

/// A single result from a bank query.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    /// Path relative to `origin_root`.
    pub path: String,
    /// Hex-encoded content hash.
    pub hash: String,
    /// File size in bytes.
    pub size_bytes: u64,
    /// Extracted headings or relevant text fragments.
    pub fragments: Vec<String>,
    /// Relevance score (higher = more relevant).
    pub score: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_result_serializes() {
        let qr = QueryResult {
            path: "docs/foo.md".into(),
            hash: "abc".into(),
            size_bytes: 100,
            fragments: vec!["heading: Foo".into()],
            score: 1.0,
        };
        let json = serde_json::to_string(&qr).unwrap();
        assert!(json.contains("docs/foo.md"));
    }
}
