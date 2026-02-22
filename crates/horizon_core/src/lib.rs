//! `horizon_core` — Horizon Runtime orchestration.
//!
//! This crate wires together the governance gates, bank loader, hypercrystal
//! pipeline, and meso layer into the four public operations:
//! - [`doctor`]: validate the environment.
//! - [`crystalize`]: build/update hypercrystal outputs.
//! - [`query`]: query the bank index.
//! - [`run`]: query + meso traversal + emit report.

pub mod crystalize;
pub mod doctor;
pub mod query;
pub mod run;

pub use crystalize::crystalize;
pub use doctor::{doctor, DoctorReport, DoctorStatus};
pub use query::query;
pub use run::run;
