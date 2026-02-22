# 020 — Origin Kernel Bank

## Purpose

The **Origin kernel bank** is the input substrate for the Horizon Runtime's
hypercrystalization pipeline. It is absorbed from the Origin repository
as a read-only knowledge bank node.

## Absorption Method: Git Subtree

Origin is absorbed using **git subtree** (recommended over submodule):

```bash
# Initial absorption
git subtree add --prefix kernel/origin <ORIGIN_REMOTE_URL> main --squash

# Update from upstream
git subtree pull --prefix kernel/origin <ORIGIN_REMOTE_URL> main --squash
```

**Why subtree over submodule?**
- Vendored snapshot: no external network dependency at build time.
- Reproducible: any clone has the full Origin content.
- No submodule drift: the content is in the git history.

## Bank Contract

### What Files Are Indexed

All regular, non-hidden files under `kernel/origin/` are indexed:

| Format | Heading Extraction | Notes |
|--------|--------------------|-------|
| `.md`, `.markdown` | Yes (lines starting with `#`) | Primary format |
| `.txt` | No | Path-indexed only |
| `.toml`, `.json`, `.yaml` | No | Path-indexed only |
| `.rs`, `.py`, etc. | No | Path-indexed only |
| Binary files | No | Path + MIME indexed |

Hidden files (names starting with `.`) and hidden directories are excluded.

### Immutability Rule

> **The runtime MUST NOT write to `kernel/origin/` during normal operation.**

- `horizon crystalize` writes to `kernel/hypercrystal/` only.
- `horizon query` and `horizon run` read from `kernel/hypercrystal/` only.
- `kernel/origin/` is treated as an immutable input snapshot.

### Crystalization Outputs

All derived outputs go to `kernel/hypercrystal/` (gitignored):

| File | Description |
|------|-------------|
| `manifest.json` | Full entry listing (path, hash, size, mime, modified_at) |
| `index.sqlite` | Queryable index with extracted headings |
| `merkle_root.txt` | Hex SHA-256 Merkle root for integrity verification |

## Integrity Verification

The Merkle root is computed as:

```
SHA256(concatenation of "path:sha256_hash" for each entry, sorted ascending by path)
```

To verify:
```bash
# Check that crystalize is deterministic
horizon crystalize
cat kernel/hypercrystal/merkle_root.txt
```

Running `horizon crystalize` twice on the same Origin content must produce
the same Merkle root.
