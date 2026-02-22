//! Meso pipeline report types.

use serde::{Deserialize, Serialize};

use crate::QueryResult;

/// The outcome of applying a single dimension lens to a query result item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionOutcome {
    /// The dimension ID (e.g. `"D01_Identity"`).
    pub dimension_id: String,
    /// Whether this dimension's invariant was satisfied.
    pub satisfied: bool,
    /// Human-readable annotation from the lens.
    pub annotation: String,
}

/// The full report produced by a meso pipeline traversal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MesoReport {
    /// The original query term.
    pub query_term: String,
    /// Name of the dimension set used.
    pub dimension_set: String,
    /// Total items evaluated.
    pub item_count: usize,
    /// Per-item dimension outcomes.
    pub items: Vec<ItemReport>,
    /// Human-readable summary.
    pub summary: String,
}

/// Per-item report in a meso traversal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemReport {
    /// The query result this report covers.
    pub result: QueryResult,
    /// Outcomes for each dimension applied.
    pub dimension_outcomes: Vec<DimensionOutcome>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meso_report_roundtrips() {
        let report = MesoReport {
            query_term: "test".into(),
            dimension_set: "Dimension52_v1".into(),
            item_count: 0,
            items: vec![],
            summary: "No items.".into(),
        };
        let json = serde_json::to_string_pretty(&report).unwrap();
        let back: MesoReport = serde_json::from_str(&json).unwrap();
        assert_eq!(back.query_term, "test");
    }
}
