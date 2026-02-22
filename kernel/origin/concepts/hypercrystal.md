# Hyper-Crystal

A **hyper-crystal** is a knowledge-bank node that is:

- **content-addressed**: every file is identified by its SHA-256 hash
- **indexed**: queryable via SQLite full-text and substring search
- **manifested**: explicit metadata per entry (path, hash, size, mime, modified_at)
- **verifiable**: a Merkle root covers all entry hashes in deterministic order
- **separable**: bank inputs (`kernel/origin/`) are distinct from runtime outputs (`kernel/hypercrystal/`)

## Lifecycle

1. **Absorption**: Origin repo is git-subtree-added into `kernel/origin/`.
2. **Crystalization**: `horizon crystalize` scans Origin and produces:
   - `kernel/hypercrystal/manifest.json` — full entry listing
   - `kernel/hypercrystal/index.sqlite` — queryable index
   - `kernel/hypercrystal/merkle_root.txt` — integrity proof
3. **Query**: `horizon query "<term>"` returns ranked results from the index.
4. **Traversal**: `horizon run "<term>"` passes results through the 52D meso pipeline.

## Integrity

The Merkle root is computed deterministically:

```
SHA256(concat("path:hash" for each entry, sorted by path))
```

This allows any party to verify the bank has not been tampered with.
