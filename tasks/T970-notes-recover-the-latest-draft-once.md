---
id: T970
title: Notes — Recover the latest draft once after a selection conflict
status: in-progress
owner: Apps notes agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:43Z
parent: T496
---

## Goal

T969 found that if another reader changes the selection, a failed save can leave the original editor stuck. Keep accepting edits to the visible draft. Use the existing Save a Copy path when the selection or revision has moved. Preserve the other version and leave late input for a closed editor ineffective.

Limit this to the Notes data controller and its tests. The T496 design branch stays unchanged during review.

## Done when

- [ ] Reproduce the lost edit with two readers and verify the latest title and body survive Save a Copy after a failed save or a revision conflict. Reopening preserves both versions and keeps libraries separate.
- [ ] A stale or repeated recovery action cannot insert a duplicate or clear a newer draft. If the recovery transaction fails, retain the text and allow another try. Keep rapid input within a render working.
- [ ] Review the correction separately from the design. Check on both Linux targets with T496 and verify the landing.

## Log

- 2026-12-23T18:43Z started
- 2026-12-23T18:43Z Starting on a separate branch from the exact T969 test input. Preserve the existing guarded update. A visible failed draft that no longer matches the selection or revision will stay available as an explicit copy. Check both stale handlers and recovery after rollback.
