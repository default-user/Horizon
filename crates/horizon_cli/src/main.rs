//! `horizon` — Horizon Runtime CLI entry point.
//!
//! ## Commands
//! - `horizon doctor`                   — Validate environment.
//! - `horizon crystalize`               — Build/update hypercrystal outputs.
//! - `horizon query "<term>"`           — Query the origin bank.
//! - `horizon run "<term>"`             — Query + meso traversal + emit report.

use std::process;

use clap::{Parser, Subcommand};
use governance::{find_config_path, gates, load_config};
use horizon_core::{crystalize, doctor, query, run};
use tracing_subscriber::EnvFilter;

/// Horizon Runtime — production-grade kernel knowledge bank and 52D Orga meso layer.
#[derive(Parser)]
#[command(
    name = "horizon",
    version,
    about = "Horizon Runtime: kernel knowledge bank + 52D Orga meso layer",
    long_about = None,
)]
struct Cli {
    /// Path to horizon.toml (default: ./horizon.toml or HORIZON_CONFIG_PATH env var).
    #[arg(long, global = true)]
    config: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate the environment and print actionable errors.
    Doctor,

    /// Build or update hypercrystal outputs deterministically.
    Crystalize,

    /// Query the origin bank index.
    Query {
        /// Search term (substring/heading match).
        term: String,
    },

    /// Query + run meso traversal + emit JSON report and summary.
    Run {
        /// Search term.
        term: String,
        /// Pipeline name (currently only "default" is supported).
        #[arg(long, default_value = "default")]
        pipeline: String,
    },
}

fn main() {
    // Initialize tracing
    let filter =
        EnvFilter::try_from_env("HORIZON_LOG_LEVEL").unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact()
        .init();

    let cli = Cli::parse();

    // Resolve config path
    let config_path = cli
        .config
        .map(std::path::PathBuf::from)
        .unwrap_or_else(find_config_path);

    // ── doctor is special: it handles gate failures itself ──────────────────
    if let Commands::Doctor = &cli.command {
        let report = doctor::doctor(&config_path);
        report.print();
        if report.has_errors() {
            process::exit(1);
        }
        return;
    }

    // ── all other commands require gates to pass ────────────────────────────

    // Gate: CONFIG_PRESENT
    if let Err(e) = gates::check_config_present(&config_path) {
        eprintln!("ERROR: {e}");
        process::exit(e.exit_code());
    }

    // Load config
    let cfg = match load_config(&config_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("ERROR loading config: {e}");
            process::exit(2);
        }
    };

    // Gate: ORIGIN_PRESENT
    if let Err(e) = gates::check_origin_present(&cfg.paths.origin_root) {
        eprintln!("ERROR: {e}");
        process::exit(e.exit_code());
    }

    // Dispatch command
    let result = match cli.command {
        Commands::Doctor => unreachable!("handled above"),

        Commands::Crystalize => crystalize::crystalize(&cfg).map(|_| ()),

        Commands::Query { term } => {
            let results = query::query(&cfg, &term);
            match results {
                Ok(r) => {
                    query::print_results(&r);
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }

        Commands::Run { term, pipeline } => {
            let report = run::run(&cfg, &term, &pipeline);
            match report {
                Ok(r) => {
                    run::print_report(&r);
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }
    };

    if let Err(e) = result {
        eprintln!("ERROR: {e:#}");
        process::exit(1);
    }
}
