---
id: D563
title: Copy by default when dragging between disks
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/16-files-app.md
---

# Copy by default when dragging between disks

Dropping a file on another disk requests Copy. Holding a modifier key during the drop requests Move.

**Decided on 28 December 2026 by the owner in T1931.**

## Context

Someone dragging a photo from Home to a USB drive might want a second copy or might want to free space in Home. In T1297 the owner asked how Finder handles this and suggested making removal a separate step.

## Options considered

Allow a modifier to request Move, require a separate Move command, or offer only Copy and leave removal to the person. In every option an ordinary drop keeps the original.

## Why

The owner preferred the Finder convention of copying by default and allowing a deliberate move in one gesture.

## Consequences

An ordinary drop leaves the photo in Home even after the copy succeeds. A modified drop requests the same checks as an explicit Move. Files must refuse the move until it can verify the destination and safely remove only the unchanged original. Someone who wants a copy can still choose Copy separately.

## Relationship to earlier decisions

This resolves Q541 and supersedes no earlier decision. [D548](D548-files-verified-move.md) governs removal after a verified move of a regular file from Home to another disk.

## Specification

See [Copy and move progress](../specs/16-files-app.md#copy-and-move-progress).
