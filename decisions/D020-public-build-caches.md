---
id: D20
title: Builds start on public caches only; our own cache is deferred
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/07-from-source-base.md
---

# D20: Builds start on public caches only; our own cache is deferred

To start, builds pull everything they can from freedesktop-sdk's public build caches and compile only the kernel and our own elements. Running our own cache is deferred until measurements show it is needed.

**Status:** decided on 2026-12-10 by the owner. Where our own cache would live is open (Q40).

## Context

A from-source build ([D18](D018-from-source-base.md)) of a whole desktop OS cannot be done from scratch on a hosted CI runner. BuildStream avoids rebuilding by downloading already-built *artifacts* from a cache server, keyed by the exact inputs of each element. freedesktop-sdk runs a public, read-only cache. GitHub's own Actions cache, 10 GB per repository, cannot hold a graph this size.

The evaluation measured, on aarch64, that 100% of freedesktop-sdk's example desktop image was already in the public cache, but that downloads ran at 2 to 10 MB/s, and that the public caches publish no usage policy, rate limit or service level. Bluefin's Dakota runs its own dedicated build and cache server ([07-from-source-base.md](../specs/07-from-source-base.md) sections 4.1, 4.2 and 5).

## Options considered

- Run our own cache from the start: a rented server running a cache service, or a small server of our own in front of object storage.
- Use the public caches only, and compile the few things they cannot hold.

## Why

The owner: "We'll see when we get there. We could just code a little server as a cloudflare worker or something. In the meantime let's use public caches like you suggested." The cost of a cache is deferred until it is shown to be needed.

## Costs and accepted consequences

- Builds depend on public caches with no published policy, which may be slow or unavailable.
- The kernel (signed with our key, so no public cache can ever hold it) and our own elements compile on every change that touches them. Whether a kernel build fits a hosted runner's time limit is to be measured.
- This reinforces the rule not to patch freedesktop-sdk elements: a patch would move a whole subtree out of the public cache and onto our runners.

## Supersedes and superseded by

Nothing.

## Where the detail lives

- [07-from-source-base.md](../specs/07-from-source-base.md) sections 4.2 (public caches), 5 (the measurements), 4.6 and 6 (what running a cache costs).
