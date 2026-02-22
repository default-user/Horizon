//! Deterministic Merkle root computation over bank entries.
//!
//! The Merkle root is computed by:
//! 1. Sorting entries by `path` (already enforced by [`scanner`]).
//! 2. Hashing `"{path}:{hash}"` for each entry.
//! 3. Combining all leaf hashes with a SHA-256 over their concatenation.
//!
//! This is intentionally simple (not a full binary Merkle tree) but deterministic
//! and auditable. A future version may use a proper binary Merkle tree.

use denotum_types::BankEntry;
use sha2::{Digest, Sha256};

/// Compute the hex-encoded Merkle root for the given entries.
///
/// Entries must be sorted by `path` (caller's responsibility).
/// Returns the empty-set root (`SHA256("")`) if `entries` is empty.
pub fn compute_merkle_root(entries: &[BankEntry]) -> String {
    let mut hasher = Sha256::new();
    for entry in entries {
        // Leaf: hash of "path:contenthash"
        let leaf = format!("{}:{}", entry.path, entry.hash);
        hasher.update(leaf.as_bytes());
    }
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;
    use denotum_types::BankEntry;

    fn make_entry(path: &str, hash: &str) -> BankEntry {
        BankEntry {
            path: path.into(),
            hash: hash.into(),
            size_bytes: 0,
            mime: "text/plain".into(),
            modified_at: 0,
        }
    }

    #[test]
    fn empty_set_returns_known_hash() {
        // SHA256 of empty input
        let root = compute_merkle_root(&[]);
        assert_eq!(
            root,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn single_entry_is_deterministic() {
        let e = make_entry("a.md", "abc123");
        let r1 = compute_merkle_root(std::slice::from_ref(&e));
        let r2 = compute_merkle_root(&[e]);
        assert_eq!(r1, r2);
    }

    #[test]
    fn different_content_different_root() {
        let e1 = make_entry("a.md", "hash1");
        let e2 = make_entry("a.md", "hash2");
        assert_ne!(compute_merkle_root(&[e1]), compute_merkle_root(&[e2]));
    }

    #[test]
    fn order_matters() {
        let ea = make_entry("a.md", "aaa");
        let eb = make_entry("b.md", "bbb");
        let r_ab = compute_merkle_root(&[ea.clone(), eb.clone()]);
        let r_ba = compute_merkle_root(&[eb, ea]);
        assert_ne!(r_ab, r_ba, "Merkle root must be order-sensitive");
    }

    #[test]
    fn root_is_64_hex_chars() {
        let e = make_entry("file.md", "deadbeef");
        let root = compute_merkle_root(&[e]);
        assert_eq!(root.len(), 64);
    }
}
