---
id: D507
title: Files keeps thumbnails in its own app storage
status: refined
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D513, D533]
refines: []
specs:
  - specs/16-files-app.md
  - specs/04-state-model.md
  - specs/20-backup.md
---

# Files keeps thumbnails in its own app storage

Files keeps its image thumbnails inside its own per-user app directory. The cache is rebuildable and separate from saved window state.

**Decided on 2026-12-23 by the owner in T636**, resolving Q506.

## Context

An image in a folder can appear as a thumbnail, in Quick Look and in the Preview app. Reusing the code that renders it leaves a separate question about who keeps the result.

## Options and rationale

T636 proposed a shared cache under `~/config/cache`, a Files-only cache there, or keeping thumbnails in memory for the session. A shared cache could save decoding work. A memory cache would leave no stored copy after exit.

The owner chose a different location.

> Within the Files app own storage.

This follows the existing convention of keeping each app’s files together. The owner gave no further reason.

## Consequences

Files owns invalidation and eviction. Another app cannot rely on access to the cache directory. A thumbnail can outlive its source, so [D533](D533-files-thumbnail-eviction.md) specifies eviction and a check before display (26 December 2026). The exclusion for `~/config/cache` does not automatically apply inside an app directory.

The original decision left the size limit, retention after sign-out and reuse through Quick Look open. [D513](D513-app-data-cache-and-temporary-folders.md) settled retention later the same day and specified the app’s cache and temporary folders.

## Related decisions and specifications

This resolves the storage location in Q506. It leaves [D168](D168-quick-look-and-preview.md) in place. See [Files](../specs/16-files-app.md), the [state model](../specs/04-state-model.md) and the [backup proposal](../specs/20-backup.md).
