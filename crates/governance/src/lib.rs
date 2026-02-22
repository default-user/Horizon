//! `governance` — Config loading, gate checks, fail-closed policy.
//!
//! This crate implements the Diamond Denotum governance gates:
//! - [`Gate::ConfigPresent`]: valid `horizon.toml` must exist.
//! - [`Gate::OriginPresent`]: `kernel/origin` must be present and readable.
//! - [`Gate::SchemaValid`]: manifests must validate against `denotum_types` schema.
//!
//! All gate failures are **hard errors** mapped to specific exit codes.

pub mod config_loader;
pub mod gates;
pub mod token;

pub use config_loader::{find_config_path, load_config};
pub use gates::{run_startup_gates, Gate, GateError, GateViolation};
pub use token::CapabilityToken;
