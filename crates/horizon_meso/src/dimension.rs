//! The 52D Orga dimension registry.
//!
//! # Uniqueness invariant
//! Dimension IDs are compile-time-unique by virtue of being variants of a single enum.
//! The `discriminant` values are stable (repr u8) and versioned under `Dimension52_v1`.
//!
//! # Versioning
//! The enum is tagged `v1`. If the set of dimensions changes, bump to `v2` and provide
//! a migration path. Never silently reorder or rename variants — that breaks the invariant.

use serde::{Deserialize, Serialize};

/// The complete 52-dimension Orga specification, version 1.
///
/// Each variant has a unique stable discriminant (repr u8).
/// Names follow the pattern `D{nn}_{label}` for easy sorting and stability.
/// The `non_camel_case_types` lint is suppressed intentionally: the `_` separator
/// is part of the versioned contract and must not be removed.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[repr(u8)]
pub enum Dimension52 {
    /// D00: Null / ground state
    D00_Null = 0,
    /// D01: Identity — what this thing is
    D01_Identity = 1,
    /// D02: Boundary — where it ends
    D02_Boundary = 2,
    /// D03: Relation — how it connects to others
    D03_Relation = 3,
    /// D04: Structure — internal organization
    D04_Structure = 4,
    /// D05: Process — how it transforms
    D05_Process = 5,
    /// D06: State — current condition
    D06_State = 6,
    /// D07: Change — delta over time
    D07_Change = 7,
    /// D08: Pattern — recurring regularities
    D08_Pattern = 8,
    /// D09: Context — situational frame
    D09_Context = 9,
    /// D10: Constraint — what limits it
    D10_Constraint = 10,
    /// D11: Resource — what it consumes/produces
    D11_Resource = 11,
    /// D12: Intent — declared purpose
    D12_Intent = 12,
    /// D13: Outcome — what results from it
    D13_Outcome = 13,
    /// D14: Feedback — response loops
    D14_Feedback = 14,
    /// D15: Scale — magnitude and scope
    D15_Scale = 15,
    /// D16: Tempo — rate/frequency
    D16_Tempo = 16,
    /// D17: Topology — spatial/logical arrangement
    D17_Topology = 17,
    /// D18: Polarity — orientation or valence
    D18_Polarity = 18,
    /// D19: Symmetry — invariance under transformation
    D19_Symmetry = 19,
    /// D20: Emergence — properties arising from interaction
    D20_Emergence = 20,
    /// D21: Coupling — degree of interdependence
    D21_Coupling = 21,
    /// D22: Coherence — internal consistency
    D22_Coherence = 22,
    /// D23: Entropy — disorder/information content
    D23_Entropy = 23,
    /// D24: Resilience — recovery capacity
    D24_Resilience = 24,
    /// D25: Redundancy — backup/overlap
    D25_Redundancy = 25,
    /// D26: Transparency — inspectability
    D26_Transparency = 26,
    /// D27: Authority — governance source
    D27_Authority = 27,
    /// D28: Trust — reliability basis
    D28_Trust = 28,
    /// D29: Risk — potential for harm
    D29_Risk = 29,
    /// D30: Value — utility or worth
    D30_Value = 30,
    /// D31: Cost — resource expenditure
    D31_Cost = 31,
    /// D32: Time — temporal dimension
    D32_Time = 32,
    /// D33: Memory — retained history
    D33_Memory = 33,
    /// D34: Attention — selective focus
    D34_Attention = 34,
    /// D35: Agency — capacity to act
    D35_Agency = 35,
    /// D36: Learning — adaptation from experience
    D36_Learning = 36,
    /// D37: Creativity — novel synthesis
    D37_Creativity = 37,
    /// D38: Communication — signal exchange
    D38_Communication = 38,
    /// D39: Cooperation — joint action
    D39_Cooperation = 39,
    /// D40: Competition — resource contention
    D40_Competition = 40,
    /// D41: Hierarchy — layered authority
    D41_Hierarchy = 41,
    /// D42: Network — distributed connections
    D42_Network = 42,
    /// D43: Flow — movement through a system
    D43_Flow = 43,
    /// D44: Threshold — tipping points
    D44_Threshold = 44,
    /// D45: Cycle — periodic recurrence
    D45_Cycle = 45,
    /// D46: Archetype — fundamental template
    D46_Archetype = 46,
    /// D47: Narrative — sequential meaning-making
    D47_Narrative = 47,
    /// D48: Symbol — compressed representation
    D48_Symbol = 48,
    /// D49: Ethics — normative evaluation
    D49_Ethics = 49,
    /// D50: Aesthetics — qualitative evaluation
    D50_Aesthetics = 50,
    /// D51: Meta — self-reference
    D51_Meta = 51,
    /// D52: Horizon — the edge of the known
    D52_Horizon = 52,
}

impl Dimension52 {
    /// The canonical string ID (e.g. `"D01_Identity"`).
    pub fn id(self) -> &'static str {
        match self {
            Self::D00_Null => "D00_Null",
            Self::D01_Identity => "D01_Identity",
            Self::D02_Boundary => "D02_Boundary",
            Self::D03_Relation => "D03_Relation",
            Self::D04_Structure => "D04_Structure",
            Self::D05_Process => "D05_Process",
            Self::D06_State => "D06_State",
            Self::D07_Change => "D07_Change",
            Self::D08_Pattern => "D08_Pattern",
            Self::D09_Context => "D09_Context",
            Self::D10_Constraint => "D10_Constraint",
            Self::D11_Resource => "D11_Resource",
            Self::D12_Intent => "D12_Intent",
            Self::D13_Outcome => "D13_Outcome",
            Self::D14_Feedback => "D14_Feedback",
            Self::D15_Scale => "D15_Scale",
            Self::D16_Tempo => "D16_Tempo",
            Self::D17_Topology => "D17_Topology",
            Self::D18_Polarity => "D18_Polarity",
            Self::D19_Symmetry => "D19_Symmetry",
            Self::D20_Emergence => "D20_Emergence",
            Self::D21_Coupling => "D21_Coupling",
            Self::D22_Coherence => "D22_Coherence",
            Self::D23_Entropy => "D23_Entropy",
            Self::D24_Resilience => "D24_Resilience",
            Self::D25_Redundancy => "D25_Redundancy",
            Self::D26_Transparency => "D26_Transparency",
            Self::D27_Authority => "D27_Authority",
            Self::D28_Trust => "D28_Trust",
            Self::D29_Risk => "D29_Risk",
            Self::D30_Value => "D30_Value",
            Self::D31_Cost => "D31_Cost",
            Self::D32_Time => "D32_Time",
            Self::D33_Memory => "D33_Memory",
            Self::D34_Attention => "D34_Attention",
            Self::D35_Agency => "D35_Agency",
            Self::D36_Learning => "D36_Learning",
            Self::D37_Creativity => "D37_Creativity",
            Self::D38_Communication => "D38_Communication",
            Self::D39_Cooperation => "D39_Cooperation",
            Self::D40_Competition => "D40_Competition",
            Self::D41_Hierarchy => "D41_Hierarchy",
            Self::D42_Network => "D42_Network",
            Self::D43_Flow => "D43_Flow",
            Self::D44_Threshold => "D44_Threshold",
            Self::D45_Cycle => "D45_Cycle",
            Self::D46_Archetype => "D46_Archetype",
            Self::D47_Narrative => "D47_Narrative",
            Self::D48_Symbol => "D48_Symbol",
            Self::D49_Ethics => "D49_Ethics",
            Self::D50_Aesthetics => "D50_Aesthetics",
            Self::D51_Meta => "D51_Meta",
            Self::D52_Horizon => "D52_Horizon",
        }
    }

    /// All 53 dimensions in canonical order (D00..D52 inclusive).
    pub fn all() -> &'static [Dimension52] {
        use Dimension52::*;
        &[
            D00_Null,
            D01_Identity,
            D02_Boundary,
            D03_Relation,
            D04_Structure,
            D05_Process,
            D06_State,
            D07_Change,
            D08_Pattern,
            D09_Context,
            D10_Constraint,
            D11_Resource,
            D12_Intent,
            D13_Outcome,
            D14_Feedback,
            D15_Scale,
            D16_Tempo,
            D17_Topology,
            D18_Polarity,
            D19_Symmetry,
            D20_Emergence,
            D21_Coupling,
            D22_Coherence,
            D23_Entropy,
            D24_Resilience,
            D25_Redundancy,
            D26_Transparency,
            D27_Authority,
            D28_Trust,
            D29_Risk,
            D30_Value,
            D31_Cost,
            D32_Time,
            D33_Memory,
            D34_Attention,
            D35_Agency,
            D36_Learning,
            D37_Creativity,
            D38_Communication,
            D39_Cooperation,
            D40_Competition,
            D41_Hierarchy,
            D42_Network,
            D43_Flow,
            D44_Threshold,
            D45_Cycle,
            D46_Archetype,
            D47_Narrative,
            D48_Symbol,
            D49_Ethics,
            D50_Aesthetics,
            D51_Meta,
            D52_Horizon,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Invariant: all dimension IDs are unique strings.
    #[test]
    fn all_dimension_ids_are_unique() {
        let all = Dimension52::all();
        let ids: HashSet<&str> = all.iter().map(|d| d.id()).collect();
        assert_eq!(ids.len(), all.len(), "Duplicate dimension IDs detected!");
    }

    /// Invariant: discriminants are unique (Rust enum guarantees this, but verify).
    #[test]
    fn all_discriminants_are_unique() {
        let all = Dimension52::all();
        let discriminants: HashSet<u8> = all.iter().map(|d| *d as u8).collect();
        assert_eq!(discriminants.len(), all.len());
    }

    /// Invariant: exactly 53 dimensions (D00..D52 inclusive).
    #[test]
    fn exactly_53_dimensions() {
        assert_eq!(Dimension52::all().len(), 53);
    }

    /// Invariant: D52_Horizon is the last dimension.
    #[test]
    fn d52_horizon_is_last() {
        let all = Dimension52::all();
        assert_eq!(*all.last().unwrap(), Dimension52::D52_Horizon);
    }

    /// Invariant: D00_Null is the first dimension.
    #[test]
    fn d00_null_is_first() {
        assert_eq!(Dimension52::all()[0], Dimension52::D00_Null);
    }

    #[test]
    fn id_matches_variant_names() {
        assert_eq!(Dimension52::D01_Identity.id(), "D01_Identity");
        assert_eq!(Dimension52::D52_Horizon.id(), "D52_Horizon");
        assert_eq!(Dimension52::D00_Null.id(), "D00_Null");
    }
}
