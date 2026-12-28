---
id: D548
title: Remove the unchanged original after a verified move to another disk
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
---

# Remove the unchanged original after a verified move to another disk

An explicit Move of a regular file from Home to another disk frees the source space by removing the original directly after verification. If the copy cannot be verified, the original changed or the operation was interrupted before removal, keep the original.

**Status** — Decided on 27 December 2026 by the owner in T1297.

## Context

A move between disks needs a copy. In T1295 the final byte arrived before the destination name existed. The destination folder could move during the copy. An edit could even preserve the file’s identity, size, permissions and modification time.

## Options considered

Keep the source until the person removes it, ask each time, move it to Trash or remove it directly once the checks pass.

## Why

The owner chose to free the space after a successful move. Keeping the source in Trash would still occupy that space.

## Consequences

The source will have no Trash entry to restore. Files must verify the destination at the requested name and ensure removal can affect only the unchanged original. A progress counter cannot establish this. Explain any incomplete outcome, including what was copied. Keep the operation unavailable until those guarantees hold.

## Relationship to earlier decisions

This resolves Q534. [D529](D529-files-transfer-requests.md) covers how Files records and runs a transfer. [D563](D563-files-drag-between-disks.md) settles which drops request a move between disks.

## Specification

See [Copy and move progress](../specs/16-files-app.md#copy-and-move-progress).
