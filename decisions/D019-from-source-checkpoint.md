---
id: D19
title: The from-source switch is tested against a two-week plan and exit criteria
status: decided
date: 2026-12-10
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: [D109]
specs:
  - specs/07-from-source-base.md
  - specs/06-build-pipeline.md
  - reference/fedora-bootc/README.md
---

# D19: The from-source switch is tested against a two-week plan and exit criteria

The first two weeks of from-source work follow the plan and exit criteria in [07-from-source-base.md](../specs/07-from-source-base.md) section 8. Until those criteria are met, the Fedora image slice is kept as the comparison baseline and the fallback.

**Status:** decided on 2026-12-10 by the orchestrator, following [D18](D018-from-source-base.md). At the checkpoint, on 2026-12-11, the owner chose to stay on the from-source base with several exit criteria not yet met ([D109](D109-stay-on-from-source-base.md)).

## Context

[D18](D018-from-source-base.md) is a bet against the evaluation's own recommendation, and its main risk is that base work swallows months, as it did for the closest precedent. The evaluation's mitigation was to time-box the switch and adopt it only if a two-week plan met its exit criteria.

The plan:

- **Week 1:** a BuildStream project on freedesktop-sdk, unpatched, with more than 95% of it served from public caches on both architectures; our kernel built on GitHub's hosted runners within the job limit; an OCI image that passes bootc's lint and is pushed to GHCR; both architectures booting under QEMU.
- **Week 2:** our own product layer, built twice and compared; the kernel signed with a test key and booted through Secure Boot with one enrollment step; a warm rebuild after a kernel bump; a bit-for-bit rebuild check on one architecture; a written comparison against the Fedora slice.

Exit criteria: both architectures boot from images built entirely in GitHub Actions (plus a cache server); the Secure Boot chain works with one enrollment step; our layer rebuilds bit-for-bit; a kernel bump goes from tag to signed image in under a day.

## Options considered

- Switch outright and delete the Fedora slice.
- Switch with a checkpoint, keeping the Fedora slice as a fallback.

## Why

So that the bet is tested against stated exit criteria, with a working fallback kept until it passes.

## Costs and accepted consequences

The Fedora slice is kept in the repository, under `reference/fedora-bootc/`, where it does not run in CI.

The plan was written before D18 removed the Containerfile. Its week-2 step that builds the product layer with a Containerfile is to be read as a BuildStream element, and its cache-server step sits beside [D20](D020-public-build-caches.md), which starts on public caches only.

## Supersedes and superseded by

Nothing. Its checkpoint was closed by [D109](D109-stay-on-from-source-base.md), which records the results against each exit criterion.

## Where the detail lives

- [07-from-source-base.md](../specs/07-from-source-base.md) sections 7 (risks) and 8 (the plan).
- [reference/fedora-bootc/README.md](../reference/fedora-bootc/README.md) and [06-build-pipeline.md](../specs/06-build-pipeline.md): the baseline.
