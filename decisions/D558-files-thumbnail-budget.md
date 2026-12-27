---
id: D558
title: Share up to 100 MB of Files thumbnails per account
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D533]
specs:
  - specs/16-files-app.md
  - specs/20-backup.md
---

# Share up to 100 MB of Files thumbnails per account

Files can use up to 100 MB (100,000,000 bytes) per account for its thumbnail cache, including database overhead. List, Large Icons and Columns share this space as needed.

**Decided on 27 December 2026 by the owner in T1742.**

## Context and options

A single picture can have several thumbnails. A folder that fits easily in List can fill the cache as soon as someone switches views. T1742 compared 32 MiB and 100 MB with the same sequence of visits.

## Why

The owner chose the larger limit. In the comparison, List used 1.59 MB for 480 generated pictures. Adding Large Icons and 60 Columns previews used 78.37 MB. On return, Files reused all 1,020 thumbnails at 100 MB and just 70 at 32 MiB.

The trial wrote uncompressed pixels at measured dimensions to a database on a memory-backed filesystem. It measured capacity. The cost of reading and writing on an installed system still needs testing.

## Consequences

The cache grows on demand. With 240 previews even the larger limit filled up. Files evicts the least recently used entries first and checks the current original before showing a stored image.

The cache survives sign-out. The system excludes it from history snapshots and backups, so keeping more snapshots does not multiply the allowance. After an account restore, Files regenerates thumbnails as the person browses. The original files keep their usual history and backup settings.

## Related decisions and specifications

This refines the space limit left open by [D533](D533-files-thumbnail-eviction.md) and changes nothing about [app cache storage](D513-app-data-cache-and-temporary-folders.md). It supersedes no earlier decision.

See [Image thumbnails](../specs/16-files-app.md#image-thumbnails-on-the-roadmap) and [Backup](../specs/20-backup.md).
