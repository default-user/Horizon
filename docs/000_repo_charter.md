# 000 — Horizon Repo Charter

## What This Is

The **Horizon Runtime** is a production-grade, fail-closed Rust monorepo that:

1. **Absorbs** the **Origin** repository as a *kernel knowledge bank* (hyper-crystal node).
2. **Crystalizes** that bank into a content-addressed, indexed, verifiable representation.
3. **Exposes** a **52D Orga meso layer** for structured traversal and analysis of bank content.

## What This Is Not

- Not a general-purpose search engine.
- Not a physics or mathematics system.
- Not a product with user-facing marketing claims.
- Not magic: every invariant, schema, and failure mode is explicit and inspectable.

## Governing Document

The canonical build contract is the **Diamond Denotum genesis seed** (`HORIZON_REPO_GENESIS_v1`),
reproduced in `docs/010_horizon_runtime.md`. That document is the source of truth for:
- Governance gates and exit codes.
- Origin absorption rules.
- Hypercrystal output contracts.
- Meso layer invariants.

## Authoring

| Role | Person |
|------|--------|
| Architect | Ande |
| Co-author | Kai (OI) |
| Implementing Engineer | Claude Code |

## Stability Guarantees

- Public CLI commands (`horizon doctor`, `crystalize`, `query`, `run`) are stable from v0.1.0.
- `denotum_types` schema is versioned; breaking changes require a major version bump.
- `Dimension52` discriminants are stable (repr u8); never reorder variants.
- `horizon.toml` format is closed-world: unknown fields are hard errors.

## Non-Goals

- This repo does not provide a web UI.
- This repo does not manage secrets.
- This repo does not modify Origin content at runtime.
