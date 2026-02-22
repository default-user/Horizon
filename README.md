# Horizon Runtime

A Rust monorepo implementing the **Horizon Runtime** — a production-grade, fail-closed
system that absorbs the **Origin** repository as a **kernel knowledge bank** (hyper-crystal node)
and exposes a **52D Orga meso layer** for structured traversal and analysis.

## Architecture

```
horizon/
  kernel/origin/        — Origin repo (absorbed as kernel knowledge bank input)
  kernel/hypercrystal/  — Derived, content-addressed, verifiable bank outputs
  crates/
    denotum_types       — Foundational types and schemas
    governance          — Config loading, gate checks, fail-closed policy
    origin_bank         — Origin loader/indexer API
    horizon_core        — Orchestration: load → crystalize → query → meso run
    horizon_meso        — 52D Orga dimension registry and traversal pipeline
    horizon_cli         — horizon binary (clap-based CLI)
```

## Quick Start

```bash
# 1. Copy example config
cp examples/minimal_config/horizon.toml .

# 2. Run doctor to validate environment
horizon doctor

# 3. Crystalize the Origin bank
horizon crystalize

# 4. Query the bank
horizon query "your search term"

# 5. Run full meso pipeline
horizon run "your search term"
```

## CLI Commands

| Command | Description |
|---------|-------------|
| `horizon doctor` | Validate environment; print actionable errors |
| `horizon crystalize` | Build/update hypercrystal outputs deterministically |
| `horizon query "<term>"` | Query the origin bank |
| `horizon run --pipeline default "<term>"` | Query + meso traversal + emit report |

## Governance Gates

The runtime is **fail-closed** by default:

| Gate ID | Rule |
|---------|------|
| `CONFIG_PRESENT` | Requires valid `horizon.toml` or exits with code 2 |
| `ORIGIN_PRESENT` | Requires `kernel/origin` present and readable or exits with code 3 |
| `SCHEMA_VALID` | All manifests validate against `denotum_types` schema or exits with code 4 |
| `NO_SECRETS` | CI checks for secrets; `.env` allows example keys only |
| `CI_GREEN` | Merge blocked unless CI passes |

## Development

```bash
cargo build --workspace
cargo test --workspace
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## License

MIT — Copyright (c) 2026 Ande Turner
