//! Dimension rule registry.
//!
//! [`build_registry`] returns a [`Vec<DimensionRule>`] with exactly one rule
//! per [`Dimension52`] variant. This is validated by the `all_dimensions_have_rules` test.

use crate::{
    lens::{
        AlwaysSatisfied, BoundaryLens, DimensionRule, IdentityLens, ResourceLens, StructureLens,
        TransparencyLens, ValueLens,
    },
    Dimension52,
};

/// Build the complete dimension rule registry for `Dimension52_v1`.
///
/// Every dimension in [`Dimension52::all()`] must have exactly one entry.
pub fn build_registry() -> Vec<DimensionRule> {
    use Dimension52::*;

    vec![
        DimensionRule::new(
            D00_Null,
            AlwaysSatisfied {
                note: "ground state — always passes",
            },
        ),
        DimensionRule::new(D01_Identity, IdentityLens),
        DimensionRule::new(D02_Boundary, BoundaryLens),
        DimensionRule::new(
            D03_Relation,
            AlwaysSatisfied {
                note: "relation links checked at graph layer",
            },
        ),
        DimensionRule::new(D04_Structure, StructureLens),
        DimensionRule::new(
            D05_Process,
            AlwaysSatisfied {
                note: "process state tracked externally",
            },
        ),
        DimensionRule::new(
            D06_State,
            AlwaysSatisfied {
                note: "state is runtime context",
            },
        ),
        DimensionRule::new(
            D07_Change,
            AlwaysSatisfied {
                note: "change detected via hash delta",
            },
        ),
        DimensionRule::new(
            D08_Pattern,
            AlwaysSatisfied {
                note: "pattern analysis requires corpus",
            },
        ),
        DimensionRule::new(
            D09_Context,
            AlwaysSatisfied {
                note: "context is caller-provided",
            },
        ),
        DimensionRule::new(
            D10_Constraint,
            AlwaysSatisfied {
                note: "constraints defined in governance crate",
            },
        ),
        DimensionRule::new(D11_Resource, ResourceLens),
        DimensionRule::new(
            D12_Intent,
            AlwaysSatisfied {
                note: "intent declared in config",
            },
        ),
        DimensionRule::new(
            D13_Outcome,
            AlwaysSatisfied {
                note: "outcomes measured post-run",
            },
        ),
        DimensionRule::new(
            D14_Feedback,
            AlwaysSatisfied {
                note: "feedback loops in pipeline",
            },
        ),
        DimensionRule::new(
            D15_Scale,
            AlwaysSatisfied {
                note: "scale measured by item count",
            },
        ),
        DimensionRule::new(
            D16_Tempo,
            AlwaysSatisfied {
                note: "tempo tracked via timestamps",
            },
        ),
        DimensionRule::new(
            D17_Topology,
            AlwaysSatisfied {
                note: "topology is directory structure",
            },
        ),
        DimensionRule::new(
            D18_Polarity,
            AlwaysSatisfied {
                note: "polarity is content-semantic",
            },
        ),
        DimensionRule::new(
            D19_Symmetry,
            AlwaysSatisfied {
                note: "symmetry verified in merkle root",
            },
        ),
        DimensionRule::new(
            D20_Emergence,
            AlwaysSatisfied {
                note: "emergent properties are post-crystalize",
            },
        ),
        DimensionRule::new(
            D21_Coupling,
            AlwaysSatisfied {
                note: "coupling measured by link graph",
            },
        ),
        DimensionRule::new(
            D22_Coherence,
            AlwaysSatisfied {
                note: "coherence: schema validation pass",
            },
        ),
        DimensionRule::new(
            D23_Entropy,
            AlwaysSatisfied {
                note: "entropy: file diversity metric",
            },
        ),
        DimensionRule::new(
            D24_Resilience,
            AlwaysSatisfied {
                note: "resilience: merkle verification",
            },
        ),
        DimensionRule::new(
            D25_Redundancy,
            AlwaysSatisfied {
                note: "redundancy: duplicate hash detection",
            },
        ),
        DimensionRule::new(D26_Transparency, TransparencyLens),
        DimensionRule::new(
            D27_Authority,
            AlwaysSatisfied {
                note: "authority: governance gates",
            },
        ),
        DimensionRule::new(
            D28_Trust,
            AlwaysSatisfied {
                note: "trust: hash-verified provenance",
            },
        ),
        DimensionRule::new(
            D29_Risk,
            AlwaysSatisfied {
                note: "risk: cargo deny check",
            },
        ),
        DimensionRule::new(D30_Value, ValueLens),
        DimensionRule::new(
            D31_Cost,
            AlwaysSatisfied {
                note: "cost: size_bytes proxy",
            },
        ),
        DimensionRule::new(
            D32_Time,
            AlwaysSatisfied {
                note: "time: modified_at field",
            },
        ),
        DimensionRule::new(
            D33_Memory,
            AlwaysSatisfied {
                note: "memory: index retention",
            },
        ),
        DimensionRule::new(
            D34_Attention,
            AlwaysSatisfied {
                note: "attention: query relevance score",
            },
        ),
        DimensionRule::new(
            D35_Agency,
            AlwaysSatisfied {
                note: "agency: capability token",
            },
        ),
        DimensionRule::new(
            D36_Learning,
            AlwaysSatisfied {
                note: "learning: index update cycle",
            },
        ),
        DimensionRule::new(
            D37_Creativity,
            AlwaysSatisfied {
                note: "creativity: cross-dimension synthesis",
            },
        ),
        DimensionRule::new(
            D38_Communication,
            AlwaysSatisfied {
                note: "communication: query/report interface",
            },
        ),
        DimensionRule::new(
            D39_Cooperation,
            AlwaysSatisfied {
                note: "cooperation: multi-crate pipeline",
            },
        ),
        DimensionRule::new(
            D40_Competition,
            AlwaysSatisfied {
                note: "competition: relevance ranking",
            },
        ),
        DimensionRule::new(
            D41_Hierarchy,
            AlwaysSatisfied {
                note: "hierarchy: workspace structure",
            },
        ),
        DimensionRule::new(
            D42_Network,
            AlwaysSatisfied {
                note: "network: dependency graph",
            },
        ),
        DimensionRule::new(
            D43_Flow,
            AlwaysSatisfied {
                note: "flow: pipeline execution order",
            },
        ),
        DimensionRule::new(
            D44_Threshold,
            AlwaysSatisfied {
                note: "threshold: gate exit codes",
            },
        ),
        DimensionRule::new(
            D45_Cycle,
            AlwaysSatisfied {
                note: "cycle: crystalize update cycle",
            },
        ),
        DimensionRule::new(
            D46_Archetype,
            AlwaysSatisfied {
                note: "archetype: denotum_types schema",
            },
        ),
        DimensionRule::new(
            D47_Narrative,
            AlwaysSatisfied {
                note: "narrative: doc sequence",
            },
        ),
        DimensionRule::new(
            D48_Symbol,
            AlwaysSatisfied {
                note: "symbol: file extension + mime",
            },
        ),
        DimensionRule::new(
            D49_Ethics,
            AlwaysSatisfied {
                note: "ethics: license check (cargo deny)",
            },
        ),
        DimensionRule::new(
            D50_Aesthetics,
            AlwaysSatisfied {
                note: "aesthetics: rustfmt + clippy",
            },
        ),
        DimensionRule::new(
            D51_Meta,
            AlwaysSatisfied {
                note: "meta: this registry is self-describing",
            },
        ),
        DimensionRule::new(
            D52_Horizon,
            AlwaysSatisfied {
                note: "horizon: the edge of what is known",
            },
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Invariant: every dimension in Dimension52::all() has exactly one rule in the registry.
    #[test]
    fn all_dimensions_have_rules() {
        let registry = build_registry();
        let registered: HashSet<u8> = registry.iter().map(|r| r.dimension as u8).collect();

        for dim in Dimension52::all() {
            assert!(
                registered.contains(&(*dim as u8)),
                "Dimension {} has no rule in the registry!",
                dim.id()
            );
        }
        assert_eq!(
            registry.len(),
            Dimension52::all().len(),
            "Registry has {} rules but there are {} dimensions",
            registry.len(),
            Dimension52::all().len()
        );
    }

    /// Invariant: no duplicate dimensions in the registry.
    #[test]
    fn no_duplicate_rules_in_registry() {
        let registry = build_registry();
        let mut seen: HashSet<u8> = HashSet::new();
        for rule in &registry {
            let disc = rule.dimension as u8;
            assert!(
                seen.insert(disc),
                "Dimension {} appears more than once in registry!",
                rule.dimension.id()
            );
        }
    }

    /// Snapshot test: apply registry to a sample item and verify key outcomes.
    #[test]
    fn registry_snapshot_on_sample_item() {
        use denotum_types::QueryResult;

        let registry = build_registry();
        let item = QueryResult {
            path: "docs/spec.md".into(),
            hash: "deadbeef".into(),
            size_bytes: 1024,
            fragments: vec!["# Specification".into()],
            score: 2.0,
        };

        let outcomes: Vec<_> = registry.iter().map(|r| r.apply(&item)).collect();

        // D01_Identity must be satisfied
        let d01 = outcomes
            .iter()
            .find(|o| o.dimension == Dimension52::D01_Identity)
            .unwrap();
        assert!(
            d01.satisfied,
            "D01_Identity must be satisfied for a valid item"
        );

        // D04_Structure must be satisfied (has headings)
        let d04 = outcomes
            .iter()
            .find(|o| o.dimension == Dimension52::D04_Structure)
            .unwrap();
        assert!(d04.satisfied);

        // D11_Resource must be satisfied (size > 0)
        let d11 = outcomes
            .iter()
            .find(|o| o.dimension == Dimension52::D11_Resource)
            .unwrap();
        assert!(d11.satisfied);

        // D26_Transparency must be satisfied (has hash)
        let d26 = outcomes
            .iter()
            .find(|o| o.dimension == Dimension52::D26_Transparency)
            .unwrap();
        assert!(d26.satisfied);

        // D30_Value must be satisfied (score > 1.0)
        let d30 = outcomes
            .iter()
            .find(|o| o.dimension == Dimension52::D30_Value)
            .unwrap();
        assert!(d30.satisfied);

        // All 53 outcomes produced
        assert_eq!(outcomes.len(), 53);
    }
}
