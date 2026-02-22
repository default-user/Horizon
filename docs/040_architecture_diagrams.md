# 040 — Architecture Diagrams

## Crate Dependency Graph

```
horizon_cli
    ├── horizon_core
    │   ├── denotum_types
    │   ├── governance
    │   │   └── denotum_types
    │   ├── origin_bank
    │   │   └── denotum_types
    │   └── horizon_meso
    │       └── denotum_types
    └── governance
```

`denotum_types` is a leaf crate with no heavy dependencies (no database, no async).

## Data Flow

```
kernel/origin/           kernel/hypercrystal/
     │                         │
     │   horizon crystalize     │
     ├─────────────────────────►│ manifest.json
     │                         │ index.sqlite
     │                         │ merkle_root.txt
     │
     │   horizon query "<term>"
     │                         │
     │         ◄───────────────┤ SQLite query → QueryResult[]
     │
     │   horizon run "<term>"
     │                         │
     │         ◄───────────────┤ QueryResult[] → Meso Pipeline → MesoReport
```

## Startup Gate Sequence

```
horizon <command>
    │
    ├── check CONFIG_PRESENT  ──fail──► exit(2) + actionable message
    │
    ├── load_config()         ──fail──► exit(2) + parse/validation error
    │
    ├── check ORIGIN_PRESENT  ──fail──► exit(3) + actionable message
    │
    └── run command
```

## Hypercrystal Pipeline

```
scan_origin(root)
    │
    │   for each file:
    │   ├── sha256_hex(content) → hash
    │   ├── size_bytes
    │   ├── mime_guess
    │   └── modified_at
    │
    ├── sort by path (deterministic)
    │
    ├── build_manifest(entries) → Manifest { merkle_root, entries, ... }
    │
    ├── write manifest.json
    │
    ├── rebuild_index(db, entries, root)
    │   └── extract_headings for .md files
    │
    └── write merkle_root.txt
```

## 52D Meso Pipeline

```
query_term
    │
    ├── query_index(db, term, limit) → Vec<QueryResult>
    │
    └── Pipeline::run(term, items)
            │
            │   for each item:
            │   └── for each DimensionRule in registry (D00..D52):
            │       └── rule.apply(item) → Outcome { satisfied, annotation }
            │
            └── MesoReport { items: [ItemReport { result, dimension_outcomes }], summary }
```
