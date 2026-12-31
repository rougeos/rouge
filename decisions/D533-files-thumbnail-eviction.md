---
id: D533
title: Evict older Files thumbnails by space used
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D558]
refines: [D507]
specs:
  - specs/16-files-app.md
  - specs/20-backup.md
---

# Evict older Files thumbnails by space used

Keep thumbnails within a space budget, evicting the least recently used first. Always recheck the original before showing a stored picture.

**Status** — Decided on 26 December 2026 by the owner in T939.

## Context

A source can disappear because someone deleted a picture, removed access or unplugged a disk. An old entry can remain even if it is no longer useful.

## Options considered

Purge entries on disappearance, distinguish temporary absence from removal, or reclaim space as the cache fills.

## Why

The owner considered even a larger cache small enough to let the space limit take care of old entries. No particular byte limit was chosen.

## Consequences

Cached bytes can outlive the original. Missing or inaccessible sources must never reveal them. A stale result falls back to an icon until a fresh picture can be generated. There is no age-based cleanup requirement.

## Relationship to earlier decisions

This refines [D507](D507-files-thumbnail-storage.md) and keeps the backup exclusions of D513. It supersedes no decision. [D558](D558-files-thumbnail-budget.md) later set the limit at 100 MB per account.

## Specifications

See [Image thumbnails](../specs/16-files-app.md#image-thumbnails-on-the-roadmap) and [Backup](../specs/20-backup.md).
