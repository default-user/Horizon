//! Content-address files with SHA-256.

use sha2::{Digest, Sha256};

/// Compute the hex-encoded SHA-256 hash of `data`.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

/// Compute the hex-encoded SHA-256 hash of a file at `path`.
pub fn hash_file(path: impl AsRef<std::path::Path>) -> std::io::Result<String> {
    let data = std::fs::read(path)?;
    Ok(sha256_hex(&data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_bytes_known_hash() {
        // SHA-256 of empty string is well-known
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn deterministic_hash() {
        let h1 = sha256_hex(b"hello world");
        let h2 = sha256_hex(b"hello world");
        assert_eq!(h1, h2);
    }

    #[test]
    fn different_content_different_hash() {
        let h1 = sha256_hex(b"foo");
        let h2 = sha256_hex(b"bar");
        assert_ne!(h1, h2);
    }
}
