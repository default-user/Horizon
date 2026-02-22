//! Capability token skeleton.
//!
//! Capability tokens gate access to sensitive operations.
//! Currently this is a typed skeleton — enforcement is enforced at each call site.

use serde::{Deserialize, Serialize};

/// The set of capabilities that can be granted to a runtime session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Capability {
    /// Allowed to read Origin bank files.
    ReadBank,
    /// Allowed to write hypercrystal outputs.
    WriteCrystal,
    /// Allowed to run meso pipeline traversal.
    RunMeso,
    /// Allowed to run doctor diagnostics.
    RunDoctor,
}

/// A capability token grants a specific set of capabilities for a session.
///
/// In the current skeleton, tokens are created programmatically.
/// Future versions will enforce cryptographic attestation.
#[derive(Debug, Clone)]
pub struct CapabilityToken {
    capabilities: std::collections::HashSet<Capability>,
}

impl CapabilityToken {
    /// Create a token with all capabilities (for trusted internal use).
    pub fn all() -> Self {
        use Capability::*;
        Self {
            capabilities: [ReadBank, WriteCrystal, RunMeso, RunDoctor]
                .into_iter()
                .collect(),
        }
    }

    /// Create a read-only token (no crystal writes, no meso run).
    pub fn read_only() -> Self {
        use Capability::*;
        Self {
            capabilities: [ReadBank, RunDoctor].into_iter().collect(),
        }
    }

    /// Returns `true` if this token grants the given capability.
    pub fn has(&self, cap: Capability) -> bool {
        self.capabilities.contains(&cap)
    }

    /// Assert that this token has the given capability; panics if not.
    ///
    /// This is intentionally a hard assertion — missing capabilities are
    /// programming errors, not recoverable runtime errors.
    pub fn require(&self, cap: Capability) {
        assert!(
            self.has(cap),
            "capability check failed: {:?} not granted in this token",
            cap
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_token_has_all_capabilities() {
        let t = CapabilityToken::all();
        assert!(t.has(Capability::ReadBank));
        assert!(t.has(Capability::WriteCrystal));
        assert!(t.has(Capability::RunMeso));
        assert!(t.has(Capability::RunDoctor));
    }

    #[test]
    fn read_only_token_cannot_write_crystal() {
        let t = CapabilityToken::read_only();
        assert!(t.has(Capability::ReadBank));
        assert!(!t.has(Capability::WriteCrystal));
        assert!(!t.has(Capability::RunMeso));
    }

    #[test]
    #[should_panic(expected = "capability check failed")]
    fn require_panics_on_missing_capability() {
        let t = CapabilityToken::read_only();
        t.require(Capability::WriteCrystal);
    }
}
