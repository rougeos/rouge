---
id: D554
title: Reserve space for app window state
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D486, D561]
refines: [D513]
specs:
  - specs/10-reactive-data.md
  - specs/16-files-app.md
---

# Reserve space for app window state

Set aside about 1 MB per app for the database that remembers windows. Keep this small store outside file history and backups.

**Decided by the owner on 27 December 2026**, choosing option 1 in T1207. This resolves Q538.

## Problem

Files can read Home but fail to open a new window when it cannot save its position. A person might need that window to free space. A database also needs space for its next write even when the rows already exist.

## Options

- Keep the database in ordinary backed-up data and handle a refused write in each app.
- Release a reserve file when storage fills. In T1632 another writer could take the freed space.
- Reserve the database space ahead of time and keep it out of snapshots. A snapshot can make an update require new blocks. The trial completed 200 updates to existing rows in each case on the target kernel.

## Why

The owner wanted to retain database-driven windows even with a full account. The owner added “I'm fine to reserve space, and I really don't think we should optimize anything related to backups/history. It's 1MB, who cares.”

The exclusion protects the reserve. There is no separate backup optimization to build.

## Cost and scope

Window positions, open folders and panel widths survive ordinary restarts. Restoring a backup can lose those details. Keep drafts, preferences and transfer records in backed-up data. Files currently stores windows and transfers together and will need to split them.

The reserve cannot cover every failure. A first launch can lack space to create it, a database can be busy and a new window may need more pages. OS T2062 and Kit T2063 cover the implementation and remaining measurements. [D561](D561-files-temporary-window.md) covers what Files offers when this happens.

## Related decisions and specifications

This refines the window part of [D513](D513-app-data-cache-and-temporary-folders.md). Thumbnail storage stays as before. See [reopening with work intact](../specs/10-reactive-data.md#reopening-with-work-intact) and [Files window state](../specs/16-files-app.md#window-state).
