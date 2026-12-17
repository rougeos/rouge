---
id: D105
title: Our own build results are cached with GitHub's built-in cache
status: decided
date: 2026-12-10
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: [D162]
specs:
  - specs/08-base-build.md
  - specs/07-from-source-base.md
---

# D105: Our own build results are cached with GitHub's built-in cache

The components we compile ourselves are kept between build runs using the cache that GitHub Actions provides. A cache server of our own stays deferred.

**Status:** decided on 2026-12-10 by the owner, on the orchestrator's proposal. It refines how [D20](D020-public-build-caches.md) is applied.

## Context

About 98% of the image comes ready-built from freedesktop-sdk's public caches ([D20](D020-public-build-caches.md)). The rest is ours and was rebuilt in every run: bootc, the tool that installs and updates the OS, takes about 18 minutes, and the kernel about 50 ([08-base-build.md](../specs/08-base-build.md)). BuildStream, the build tool, normally shares results through a dedicated cache server, which the project does not run.

## Options considered

1. **Rebuild every time.** Simple, and slow: every change to anything waits for bootc and the kernel.
2. **GitHub's built-in cache,** which saves a folder at the end of a run and restores it at the start of the next. Free, nothing to operate, limited in size per repository. Chosen.
3. **A cache server of our own** ([Q40](../specs/open-questions.md)). More capable and independent of GitHub, but something to build, host and pay for.

## Why

The owner asked whether the rebuild was happening in GitHub Actions and whether a cache step could be used there, then said: "Go for adding cache." It is the cheapest thing that removes the wait, and it needs no new infrastructure.

## Costs and accepted consequences

- GitHub's cache has a size limit per repository and evicts old entries, so a cold build will still happen from time to time.
- The cache must not hide reproducibility problems: the comparison of two builds for bit-for-bit identity ([D10](D010-reproducibility-definition.md)) runs with this cache switched off.
- The build remains tied to one hosting service for its speed, though not for its correctness.

## Supersedes and superseded by

Supersedes nothing. A cache server of our own remains open as Q40.

## Where the detail lives

- [08-base-build.md](../specs/08-base-build.md): build times, and what is and is not served by the public caches.
- [07-from-source-base.md](../specs/07-from-source-base.md): how BuildStream's caches work.
