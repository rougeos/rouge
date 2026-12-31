---
id: T970
title: Notes — Recover the latest draft once after a selection conflict
status: done
owner: Apps notes agent
area: apps
created: 2026-12-23
updated: 2026-12-30T23:24Z
parent: T496
---

## Goal

T969 found that if another reader changes the selection, a failed save can leave the original editor stuck. Keep accepting edits to the visible draft. Use the existing Save a Copy path when the selection or revision has moved. Preserve the other version and leave late input for a closed editor ineffective.

Limit this to the Notes data controller and its tests. The T496 design branch stays unchanged during review.

## Done when

- [x] Reproduce the lost edit with two readers and verify the latest title and body survive Save a Copy after a failed save or a revision conflict. Reopening preserves both versions and keeps libraries separate.
- [x] A stale or repeated recovery action cannot insert a duplicate or clear a newer draft. If the recovery transaction fails, retain the text and allow another try. Keep rapid input within a render working.
- [x] Review the correction separately from the design. Check on both Linux targets with T496 and verify the landing.

## Log

- 2026-12-23T18:43Z started
- 2026-12-23T18:43Z Starting on a separate branch from the exact T969 test input. Preserve the existing guarded update. A visible failed draft that no longer matches the selection or revision will stay available as an explicit copy. Check both stale handlers and recovery after rollback.
- 2026-12-23T18:45Z The new SQLite tests failed on 8874f63db before changing the controller. The first Retry stayed in save and a conflict copy used the old body. Both now pass. Tracking the particular failed action also prevents a retained Retry from being mistaken for consent to copy the same text.
- 2026-12-23T18:47Z The closed-reader case reproduced two faults before the final guard. A retained Save a Copy inserted an extra note, then a plain field handler could overwrite the selected body with a late value. A distinct closed state rejects both. Mounting installs the currently displayed action.
  - Strict Notes types passed. The nonvisual suite passed all 12 checks on macOS and Linux arm64. The Linux run used a locally prepared bundle and the shared machine lock. The 19 T969 cases also passed with updated recovery expectations, covering a real writer lock, rollback, copy selection and reopened rows.
  - Unsigned two-file patch f949da20cb6a9ab57fef91952f7829b323d5235757491072e81254a3a8498ec4 sent to Apps. No schema, UI, preview or storage changes.
- 2026-12-23T18:47Z checked: Reproduce the lost edit with two readers and verify the latest title and body survive Save a Copy after a failed save or a revision conflict. Reopening preserves both versions and keeps libraries separate.
- 2026-12-23T18:47Z checked: A stale or repeated recovery action cannot insert a duplicate or clear a newer draft. If the recovery transaction fails, retain the text and allow another try. Keep rapid input within a render working.
- 2026-12-23T18:47Z blocked: Waiting for Apps review. Both-target checks and landing remain with T496.
- 2026-12-23T18:48Z Signed 6dd77e8ca3b13fb31e9076d6e8f40cb8c3071eaa on kit/t970-notes-recovery locally after review. Verified parent 8874f63db112402147b7789f874c53b5ef3156b2, the signature header and the two-file committed diff byte for byte against the approved patch. No push.
- 2026-12-23T18:48Z blocked: Waiting for T496 design review before the shared run and Linux x86_64 verification.
- 2026-12-23T18:48Z Reviewed the recovery paths and verified that the two-file commit matches the approved patch. Compared the branch heads. The registered preview is unchanged at 8874f63db.
- 2026-12-30T14:40Z The T496 design is approved. I checked the Notes package at 7d28a2974a. It includes the tests for a changed selection, a newer revision and a closed editor.
  - The selection case edits the rejected draft, invokes Save a Copy twice and checks that exactly one copy survives reopening. The earlier 34 local checks in T978 passed.
- 2026-12-30T14:40Z blocked: Waiting for Kit’s editor in T791 and the T978 package run on both Linux architectures. Verify the recovery cases in that run and on main.
- 2026-12-30T23:24Z unblocked: The real editor and recovery controller are on main in desktop 82.
- 2026-12-30T23:24Z I checked the Notes test output from arm64 run 52782384825 and x86_64 run 52782407762. The tests for selection changes, stale actions, two readers, saving a copy and keeping a newer revision passed on both. The controller and tests match main at 3fe5ae3bbe.
- 2026-12-30T23:24Z checked: Review the correction separately from the design. Check on both Linux targets with T496 and verify the landing.
- 2026-12-30T23:24Z done

## Result

Save a Copy preserves the latest edit exactly once and leaves the newer saved version intact. Verified both Linux targets and the landing with Notes.
