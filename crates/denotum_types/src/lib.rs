//! `denotum_types` — Foundational types and schemas for the Horizon Runtime.
//!
//! This crate defines the closed-world data model:
//! - [`HorizonConfig`]: parsed `horizon.toml` configuration.
//! - [`BankEntry`]: a single indexed entry from the Origin knowledge bank.
//! - [`Manifest`]: the hypercrystal manifest (paths, hashes, sizes, timestamps).
//! - [`QueryResult`]: a bank query result item.
//! - [`MesoReport`]: the output of a meso pipeline traversal.
//!
//! **No database dependencies.** All types are `serde`-serializable.

pub mod config;
pub mod manifest;
pub mod query;
pub mod report;

pub use config::{ConfigError, CrystalConfig, HorizonConfig, MesoConfig, PathsConfig, QueryConfig};
pub use manifest::{BankEntry, Manifest};
pub use query::QueryResult;
pub use report::{DimensionOutcome, ItemReport, MesoReport};
