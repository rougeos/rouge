---
id: D32
title: An app's folder holds its data, not necessarily its code
status: refined
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D34]
specs:
  - specs/03-app-model.md
  - specs/04-state-model.md
  - specs/20-backup.md
---

# D32: An app's folder holds its data, not necessarily its code

A user's `apps/<app>` folder holds that app's data. It does not have to hold the app itself; where the app's code lives is the system's choice.

**Status:** decided on 2026-12-10 by the owner. The orchestrator's first placement of app code under this decision, a machine-level cache shared by all users, was replaced by [D34](D034-no-shared-cache.md) with per-user storage.

## Context

The founding brief wants one folder per app, "close to how it works in iOS", so that removing apps and config leaves a clean system. With a machine-level runtime cache just decided ([D31](D031-runtime-cache.md)), the question was whether an app's own code also had to sit in its folder. The owner: "In apps, it's only the data, it doesn't need to be the app too. That part is up to us (the app could be in cache)."

## Options considered

- Each app's folder holds its code and its data, as an earlier draft proposed (one Flatpak installation per app).
- Each app's folder holds only its data, and the code lives wherever suits the implementation. Chosen.

## Why

The owner separated what belongs to the user, an app's data, from the code, which can be downloaded again, and left the placement of code to the implementation. No further reason was recorded.

## Costs and accepted consequences

- The folder holds the app's data and a small record of the app (its ID, origin, version and the permissions the user granted). Deleting the folder removes the app: the store notices and uninstalls the code.
- Backup can skip app code and reinstall apps from those records ([20-backup.md](../specs/20-backup.md) section 1.2).
- Placement as it stands after [D34](D034-no-shared-cache.md): app code and runtimes are in one ordinary Flatpak installation per user, under `config/flatpak` (its own subvolume, left out of snapshots), treated as a cache that can be deleted and downloaded again. It was first placed under `config/cache/flatpak`; it moved on 2026-12-18 (task T091), because an app granted the user's cache folder would otherwise have reached the installation: every app's code and the permission overrides.

## Supersedes and superseded by

Its first placement (app code in the machine's shared cache, beside the runtimes of [D31](D031-runtime-cache.md)) was superseded by [D34](D034-no-shared-cache.md). The decision itself, data only in `apps/<app>`, stands.

## Where the detail lives

- [03-app-model.md](../specs/03-app-model.md) sections 4.1 (the per-user installation), 4.2 (the app record) and 6 (layout).
- [04-state-model.md](../specs/04-state-model.md) section 1.1.
