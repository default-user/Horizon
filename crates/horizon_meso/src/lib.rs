//! `horizon_meso` — 52D Orga meso layer.
//!
//! This crate provides:
//! - [`Dimension52`]: compile-time enumeration of all 52 dimensions (versioned).
//! - [`Lens`] and [`DimensionRule`]: traits for applying dimension logic.
//! - [`Pipeline`]: runs a sequence of dimensions over a query result set.
//! - [`registry`]: the full dimension rule registry (one rule per dimension).
//!
//! **Invariants** (enforced by tests):
//! - All 52 dimension IDs are unique (compile-time enum).
//! - Every dimension has exactly one rule attached (runtime test in [`registry`]).
//! - Each dimension group has at least one snapshot test.

pub mod dimension;
pub mod lens;
pub mod pipeline;
pub mod registry;

pub use dimension::Dimension52;
pub use lens::{DimensionRule, Lens, Outcome};
pub use pipeline::{Pipeline, PipelineConfig};
pub use registry::build_registry;
