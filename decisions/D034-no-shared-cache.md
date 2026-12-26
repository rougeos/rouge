---
id: D34
title: No shared cache for now; each user's apps and runtimes are their own
status: decided
date: 2026-12-10
decided_by: owner
supersedes: [D31]
superseded_by: []
refined_by: [D191]
specs:
  - specs/03-app-model.md
  - specs/04-state-model.md
  - specs/05-agent-runtime.md
---

# D34: No shared cache for now; each user's apps and runtimes are their own

Nothing is shared between users for now. Each user's apps and runtimes are downloaded, stored and updated separately, inside that user's encrypted folder. Sharing between users is deferred.

**Status:** decided on 2026-12-10 by the owner. Where the per-user copies live is the orchestrator's placement, given with the decision: one ordinary Flatpak installation per user, kept in the user's folder as a cache that can be deleted and downloaded again, with `apps/<app>` holding data only. Sharing is a later question (Q58).

## Context

[D31](D031-runtime-cache.md) had put a cache of Flatpak runtimes at machine level, shared by all users, and the first placement under [D32](D032-app-folders-hold-data.md) had added app code to it. That cache holds code that every user's apps run, outside any user's encrypted folder. Someone with the disk could plant modified code in it, so it had to be protected. Two routes were worked out ([04-state-model.md](../specs/04-state-model.md) section 4.1):

1. **Put the cache inside the machine's encrypted area.** This stops planting but not rollback: an older, validly signed runtime with known flaws could be put back. The area would have to share free space with users' folders, and every read would pay for decryption.
2. **Leave it unencrypted but have the kernel verify every file on every read** (composefs and fs-verity), with the expected digests kept in each user's folder. This stops planting and rollback, but Flatpak has no support for it, so we would build it.

The owner had already said of an earlier, more elaborate proposal that it "sounds very complicated", and that they would not go with a design they could not follow.

## Options considered

- A shared cache protected by the machine's encrypted area.
- A shared cache verified by the kernel, with our own Flatpak work.
- No shared cache: each user keeps their own. Chosen.

## Why

Simplicity. The owner: "Actually, let's not worry about sharing cache for now. That will be easier. We can worry about that at a later time. Each user will get app updates separately." Simplicity is a criterion the owner had stated in this discussion: a design they cannot follow is not one they will choose.

## Costs and accepted consequences

- **Disk per user.** Every user stores their own copy of every app and runtime they use: roughly 2 to 4.5 GB of runtimes per user with a few apps, before the apps. Two users with the same apps store everything twice.
- **Downloads per user**, at install and at every update.
- **A signed-out user's apps do not update**, because their folder is encrypted. Updates happen after they sign in; an app started before its update finishes runs the old version, including any unpatched security fix.
- **Container images are per user too.** Each user who runs agents downloads the agent base image, estimated at several GB.
- In exchange, the machine holds nothing but the OS and the few shared values ([D30](D030-shared-config.md)), and removing a user removes everything of theirs.

## Supersedes and superseded by

Supersedes the cache in [D31](D031-runtime-cache.md) and the first placement under [D32](D032-app-folders-hold-data.md). The work done on a shared cache is kept on record for Q58, which replaced the earlier questions Q14 and Q53.

## Where the detail lives

- [03-app-model.md](../specs/03-app-model.md) sections 4.1 (one installation per user) and 4.3 (what this costs).
- [04-state-model.md](../specs/04-state-model.md) section 4.1 (the shared-cache design and its protection routes, kept for Q58).
- [05-agent-runtime.md](../specs/05-agent-runtime.md) section 2, "Where environments and images are stored".
