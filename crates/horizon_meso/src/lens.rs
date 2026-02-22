//! Lens and DimensionRule traits.
//!
//! A [`Lens`] applies a single dimension to a query result item and produces an [`Outcome`].
//! A [`DimensionRule`] is a named, boxed lens associated with a [`Dimension52`] variant.

use denotum_types::QueryResult;

use crate::Dimension52;

/// The outcome of applying a dimension lens to a single item.
#[derive(Debug, Clone)]
pub struct Outcome {
    /// The dimension this outcome is for.
    pub dimension: Dimension52,
    /// Whether the dimension's invariant was satisfied for this item.
    pub satisfied: bool,
    /// Human-readable annotation.
    pub annotation: String,
}

/// A lens applies a dimension rule to a single [`QueryResult`] item.
pub trait Lens: Send + Sync {
    /// Apply this lens to `item` in the context of `dimension`.
    fn apply(&self, dimension: Dimension52, item: &QueryResult) -> Outcome;
}

/// A named dimension rule: a [`Dimension52`] variant plus its [`Lens`] implementation.
pub struct DimensionRule {
    pub dimension: Dimension52,
    pub lens: Box<dyn Lens>,
}

impl DimensionRule {
    pub fn new(dimension: Dimension52, lens: impl Lens + 'static) -> Self {
        Self {
            dimension,
            lens: Box::new(lens),
        }
    }

    pub fn apply(&self, item: &QueryResult) -> Outcome {
        self.lens.apply(self.dimension, item)
    }
}

// ── Built-in lens implementations ────────────────────────────────────────────

/// A lens that always marks its dimension as satisfied.
/// Used for dimensions that currently have no meaningful rule.
pub struct AlwaysSatisfied {
    pub note: &'static str,
}

impl Lens for AlwaysSatisfied {
    fn apply(&self, dimension: Dimension52, item: &QueryResult) -> Outcome {
        Outcome {
            dimension,
            satisfied: true,
            annotation: format!("[{}] {} — {}", dimension.id(), item.path, self.note),
        }
    }
}

/// A lens that checks whether the item's `path` is non-empty.
/// Used for D01_Identity.
pub struct IdentityLens;

impl Lens for IdentityLens {
    fn apply(&self, dimension: Dimension52, item: &QueryResult) -> Outcome {
        let satisfied = !item.path.is_empty();
        Outcome {
            dimension,
            satisfied,
            annotation: if satisfied {
                format!("[D01_Identity] item has identity: `{}`", item.path)
            } else {
                "[D01_Identity] FAIL: item has no path (identity undefined)".into()
            },
        }
    }
}

/// A lens that checks whether the item's path has a file extension (boundary).
/// Used for D02_Boundary.
pub struct BoundaryLens;

impl Lens for BoundaryLens {
    fn apply(&self, dimension: Dimension52, item: &QueryResult) -> Outcome {
        let has_ext = std::path::Path::new(&item.path).extension().is_some();
        Outcome {
            dimension,
            satisfied: has_ext,
            annotation: if has_ext {
                format!(
                    "[D02_Boundary] `{}` has a defined boundary (extension)",
                    item.path
                )
            } else {
                format!(
                    "[D02_Boundary] `{}` has no extension — boundary undefined",
                    item.path
                )
            },
        }
    }
}

/// A lens that checks whether the item has extracted headings (structure).
/// Used for D04_Structure.
pub struct StructureLens;

impl Lens for StructureLens {
    fn apply(&self, dimension: Dimension52, item: &QueryResult) -> Outcome {
        let has_structure = !item.fragments.is_empty();
        Outcome {
            dimension,
            satisfied: has_structure,
            annotation: if has_structure {
                format!(
                    "[D04_Structure] `{}` has {} structural fragments",
                    item.path,
                    item.fragments.len()
                )
            } else {
                format!(
                    "[D04_Structure] `{}` has no structural fragments",
                    item.path
                )
            },
        }
    }
}

/// A lens that checks whether the item has non-zero size (resource).
/// Used for D11_Resource.
pub struct ResourceLens;

impl Lens for ResourceLens {
    fn apply(&self, dimension: Dimension52, item: &QueryResult) -> Outcome {
        let satisfied = item.size_bytes > 0;
        Outcome {
            dimension,
            satisfied,
            annotation: format!(
                "[D11_Resource] `{}` consumes {} bytes",
                item.path, item.size_bytes
            ),
        }
    }
}

/// A lens that checks whether the item has a relevance score > 1.0 (value).
/// Used for D30_Value.
pub struct ValueLens;

impl Lens for ValueLens {
    fn apply(&self, dimension: Dimension52, item: &QueryResult) -> Outcome {
        let satisfied = item.score > 1.0;
        Outcome {
            dimension,
            satisfied,
            annotation: format!(
                "[D30_Value] `{}` relevance score: {:.2}",
                item.path, item.score
            ),
        }
    }
}

/// A lens for D26_Transparency: the item's hash is non-empty (inspectable).
pub struct TransparencyLens;

impl Lens for TransparencyLens {
    fn apply(&self, dimension: Dimension52, item: &QueryResult) -> Outcome {
        let satisfied = !item.hash.is_empty();
        Outcome {
            dimension,
            satisfied,
            annotation: format!(
                "[D26_Transparency] `{}` hash: {}",
                item.path,
                if satisfied { &item.hash } else { "(missing)" }
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_item() -> QueryResult {
        QueryResult {
            path: "docs/test.md".into(),
            hash: "abc123".into(),
            size_bytes: 512,
            fragments: vec!["# Test Heading".into()],
            score: 2.0,
        }
    }

    #[test]
    fn identity_lens_satisfied_for_valid_item() {
        let item = sample_item();
        let outcome = IdentityLens.apply(Dimension52::D01_Identity, &item);
        assert!(outcome.satisfied);
        assert!(outcome.annotation.contains("D01_Identity"));
    }

    #[test]
    fn boundary_lens_satisfied_for_md_file() {
        let item = sample_item();
        let outcome = BoundaryLens.apply(Dimension52::D02_Boundary, &item);
        assert!(outcome.satisfied);
    }

    #[test]
    fn structure_lens_satisfied_with_fragments() {
        let item = sample_item();
        let outcome = StructureLens.apply(Dimension52::D04_Structure, &item);
        assert!(outcome.satisfied);
    }

    #[test]
    fn structure_lens_fails_without_fragments() {
        let mut item = sample_item();
        item.fragments.clear();
        let outcome = StructureLens.apply(Dimension52::D04_Structure, &item);
        assert!(!outcome.satisfied);
    }

    #[test]
    fn resource_lens_satisfied_for_nonzero_size() {
        let item = sample_item();
        let outcome = ResourceLens.apply(Dimension52::D11_Resource, &item);
        assert!(outcome.satisfied);
    }

    #[test]
    fn value_lens_satisfied_for_high_score() {
        let item = sample_item();
        let outcome = ValueLens.apply(Dimension52::D30_Value, &item);
        assert!(outcome.satisfied);
    }

    #[test]
    fn transparency_lens_satisfied_with_hash() {
        let item = sample_item();
        let outcome = TransparencyLens.apply(Dimension52::D26_Transparency, &item);
        assert!(outcome.satisfied);
    }

    #[test]
    fn always_satisfied_lens_never_fails() {
        let item = sample_item();
        let lens = AlwaysSatisfied {
            note: "no rule yet",
        };
        let outcome = lens.apply(Dimension52::D00_Null, &item);
        assert!(outcome.satisfied);
    }
}
