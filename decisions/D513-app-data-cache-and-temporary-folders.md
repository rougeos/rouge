---
id: D513
title: Each app has data, cache and temporary folders
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D474, D554]
refines: [D507]
specs:
  - specs/03-app-model.md
  - specs/04-state-model.md
  - specs/16-files-app.md
  - specs/20-backup.md
---

# Each app has data, cache and temporary folders

Each app gets `data/`, `cache/` and `tmp/` under `~/apps/<id>/`, exposed through its environment. Files keeps thumbnails in its cache across sign-outs, and the system automatically excludes app caches and temporary files from history and backups.

**Decided on 2026-12-23 by the owner in T682**, resolving Q511.

## Context

Files can rebuild a thumbnail from its original. Saving the thumbnail can avoid decoding the same image at every sign-in. Including it in snapshots can leave a small copy of a deleted image in earlier backups. Files also saves the state of open windows, which should survive a restore.

## Options and rationale

T682 considered keeping thumbnails in memory until sign-out, backing them up with the other Files data, or retaining them locally and excluding them from history and backup. The owner chose local retention and specified a common directory layout for all apps. This gives the built-in backup tool a predictable way to skip rebuildable files. The owner gave no further reason for the choice.

**Refined on 29 December 2026.** [D474](D474-temporary-files-in-one-folder-for-ten-days.md) says how long temporary files stay, and puts a sandboxed app's `/tmp` in the same folder.

**Refined on 27 December 2026.** [D554](D554-window-state-reserve.md) moves window state alone to reserved storage outside history and backups. The original layout below describes the earlier choice.

## Consequences

Keep the Files window database in `~/apps/com.rougeos.Files/data/` and thumbnails in `~/apps/com.rougeos.Files/cache/`. The cache may be empty after restore. Files must verify the current original before reusing a thumbnail. The size limit remains open.

OS and Kit need to supply the corresponding XDG locations and a private destination for temporary-file APIs to both image apps and Flatpaks. T756 and T757 cover the exact environment, existing accounts and the exclusions. T657 records the current temporary directories. The decision leaves the implementation of temporary storage open.

## Related decisions and specifications

This refines [D507](D507-files-thumbnail-storage.md). See the [app model](../specs/03-app-model.md), [state model](../specs/04-state-model.md), [Files](../specs/16-files-app.md#image-thumbnails-on-the-roadmap) and [backup design](../specs/20-backup.md).
