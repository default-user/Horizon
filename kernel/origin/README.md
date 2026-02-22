# Origin — Kernel Knowledge Bank for the Horizon Runtime

This directory contains the **Origin knowledge bank** absorbed into the Horizon Runtime
as a kernel node (hyper-crystal substrate).

## Absorption Method

Origin is absorbed via **git subtree** (reproducible, vendored, no submodule drift):

```bash
git subtree add --prefix kernel/origin <ORIGIN_REMOTE> main --squash
```

To update from upstream:

```bash
git subtree pull --prefix kernel/origin <ORIGIN_REMOTE> main --squash
```

## Contract

| Rule | Description |
|------|-------------|
| **Read-only** | The Horizon Runtime reads Origin content; it does not mutate it. |
| **Crystalize separately** | All derived outputs go to `kernel/hypercrystal/`, not here. |
| **Versioned** | Subtree absorptions are squash-merged with a clear commit message. |

## Formats Accepted

All files in this directory tree are indexed as bank inputs:

- Markdown (`.md`, `.markdown`) — headings extracted as search fragments.
- Plain text (`.txt`) — indexed by path.
- Other formats — indexed by path and MIME guess; no heading extraction.

## Immutability Rule

> The runtime MUST NOT write to `kernel/origin/` during normal operation.
> Only `horizon crystalize` writes to `kernel/hypercrystal/`.

## Placeholder Notice

This directory is a **placeholder** for the Origin repo subtree.
To populate it with the real Origin content, run:

```bash
git subtree add --prefix kernel/origin <ORIGIN_REMOTE_URL> main --squash
```

Then run `horizon crystalize` to build the hypercrystal outputs.
