# 010 — Horizon Runtime

## Overview

The **Horizon Runtime** is the executable system that:

1. Loads configuration from `horizon.toml`.
2. Validates the environment via governance gates.
3. Operates on the Origin knowledge bank via four CLI commands.

## CLI Commands

### `horizon doctor`

Validates the runtime environment and prints an actionable diagnostic report.

```
horizon doctor [--config PATH]
```

Checks performed (in order):
1. `CONFIG_PRESENT` — `horizon.toml` exists and is readable.
2. `CONFIG_VALID` — Config parses and validates (no unknown fields, all required fields present).
3. `ORIGIN_PRESENT` — `kernel/origin` exists, is a directory, and is non-empty.
4. `HYPERCRYSTAL_MANIFEST` — `manifest.json` exists (warning if absent).
5. `HYPERCRYSTAL_INDEX` — `index.sqlite` exists (warning if absent).
6. `HYPERCRYSTAL_MERKLE` — `merkle_root.txt` exists (warning if absent).

Exit code: 0 (healthy), 1 (errors present).

---

### `horizon crystalize`

Builds or updates hypercrystal outputs deterministically from Origin content.

```
horizon crystalize [--config PATH]
```

Operations:
1. Scan `kernel/origin/` recursively (skip hidden files).
2. Hash each file (SHA-256).
3. Write `manifest.json` (path, hash, size, mime, modified_at per entry).
4. Build/rebuild SQLite index with heading extraction for Markdown files.
5. Compute and write Merkle root (deterministic order: sorted by path).

Outputs (all in `hypercrystal_root`):
- `manifest.json`
- `index.sqlite`
- `merkle_root.txt`

Exit code: 0 (success), 2 (config missing), 3 (origin missing), 1 (other error).

---

### `horizon query "<term>"`

Queries the bank index for entries matching `term` (case-insensitive substring).

```
horizon query "<term>" [--config PATH]
```

- Searches `path` and extracted headings.
- Returns up to `query.default_limit` results.
- Results sorted by relevance (path match = 2.0, heading match = 1.0).

Exit code: 0 (success), 2 (config/index missing), 1 (query error).

---

### `horizon run "<term>"`

Queries the bank and runs the 52D meso pipeline over results.

```
horizon run "<term>" [--pipeline default] [--config PATH]
```

- Performs the same query as `horizon query`.
- Passes results through all 53 dimension rules.
- Emits a JSON report + human-readable summary.

---

## Configuration (`horizon.toml`)

The config is **closed-world**: unknown fields are hard errors.

```toml
[paths]
origin_root = "kernel/origin"
hypercrystal_root = "kernel/hypercrystal"

[crystal]
index_db = "index.sqlite"
manifest = "manifest.json"
merkle_root = "merkle_root.txt"
hash = "sha256"

[query]
default_limit = 50

[meso]
dimension_set = "Dimension52_v1"
```

### Config lookup order

1. `--config PATH` CLI flag.
2. `HORIZON_CONFIG_PATH` environment variable.
3. `./horizon.toml` in the current working directory.

---

## Governance Gates

| Gate ID | Condition | Exit Code |
|---------|-----------|-----------|
| `CONFIG_PRESENT` | `horizon.toml` must exist and be a file | 2 |
| `ORIGIN_PRESENT` | `kernel/origin` must be a non-empty directory | 3 |
| `SCHEMA_VALID` | All manifests validate against `denotum_types` schema | 4 |

All gates are **fail-closed**: the first failure stops execution.

---

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `HORIZON_CONFIG_PATH` | Path to `horizon.toml` | `./horizon.toml` |
| `HORIZON_LOG_LEVEL` | Log level (`trace`, `debug`, `info`, `warn`, `error`) | `info` |
