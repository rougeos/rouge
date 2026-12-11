---
id: D31
title: Beyond the OS, the machine holds shared values and a runtime cache
status: superseded
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: [D34]
refined_by: [D110, D111]
specs:
  - specs/04-state-model.md
  - specs/03-app-model.md
---

# D31: Beyond the OS, the machine holds shared values and a runtime cache

Beyond the OS itself, the machine would hold two things: the few shared values that are required ([D30](D030-shared-config.md)), and a cache of Flatpak runtimes shared by all users. The cache would hold no settings or secrets and could be deleted without losing anything.

**Status:** superseded on 2026-12-10 by [D34](D034-no-shared-cache.md), which deferred the cache. The shared values part stands: the machine now holds the shared values only.

## Context

Flatpak apps are built on shared *runtimes*, sets of base libraries of 0.67 to 1.12 GB each. Users' folders are encrypted separately ([D28](D028-verified-os-encrypted-users.md)), so two users cannot share one copy of a runtime inside their folders. The state-model proposal at the time recommended a machine-level, read-only cache of public runtimes, written only by a privileged service, to avoid storing and downloading them once per user.

The owner: "It should be the few required shared values + a cache for flatpak runtimes."

## Options considered

- Each user keeps their own runtimes.
- A machine-level cache of public runtimes shared by all users. Chosen at the time.
- A further proposal, a shared cache of container base images, was left open (then Q53).

## Why

The owner did not state a reason. The proposal it answered had argued for the cache on disk space and download size, about 2 to 4.5 GB saved per additional user.

## Costs and accepted consequences

As understood at the time: deciding when a runtime is unused is hard when signed-out users' needs are invisible; and a cache of code that every user's apps run must be protected against someone tampering with the disk offline.

## Supersedes and superseded by

Superseded by [D34](D034-no-shared-cache.md). In between, [D32](D032-app-folders-hold-data.md)'s first placement extended the cache from runtimes to app code. Protecting a shared cache then turned out to need either an encrypted area for the machine, which does not stop an old copy being put back, or kernel verification of every file read, which Flatpak does not support. The owner chose to drop the shared cache for now rather than take on either. Sharing between users is a later question (Q58), and the earlier design is kept on record in [04-state-model.md](../specs/04-state-model.md) section 4.1.

The shared values part, which stands, was refined on 2026-12-11 by [D110](D110-machine-area.md) (how they are protected) and [D111](D111-account-cards.md) (account cards kept beside them).

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) section 4.1: the shared-cache design, kept for Q58.
- [03-app-model.md](../specs/03-app-model.md) section 3: runtime sizes.
