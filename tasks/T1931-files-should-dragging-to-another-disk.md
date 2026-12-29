---
id: T1931
title: Files — Should dragging to another disk ever move the original?
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-28T15:39Z
parent: T1297
---

## Goal

Decide which drag gestures can request a move to another disk. T1297 already covers what happens after a person explicitly requests Move and the copy passes verification.

The owner, 27 December 2026 in T1297, suggested making a drop on external media copy the file and leaving removal as a second step.

## Choice

Finder copies when you drag to a different disk. Holding ⌘ during the drag moves the file. It also offers ⌘C followed by ⌥⌘V to move it. [Apple’s shortcuts](https://support.apple.com/en-us/102650) cover both.

I’d keep an ordinary drop as Copy. Someone deliberately moving a large file could hold a modifier to move it in one step. An explicit Move would still require verifying the copy and the unchanged original.

Should dragging between disks ever move a file?

1. Copy by default. Allow a modifier to request Move, as in Finder.
2. Always copy on drop. Keep Move as a separate command.
3. Always copy between disks. Leave removal to me as a second step.

Lean: 1

## Answer

- 2026-12-28T13:08Z option 1: Copy by default. Allow a modifier to request Move, as in Finder.

## Done when

- [x] Record the ordinary drop and whether a modifier can request a move, keeping the unverified transfer refusal in place.

## Log

- 2026-12-27T02:57Z asked: Finder copies when you drag to a different disk. Holding ⌘ during the drag moves the file. It also offers ⌘C followed by ⌥⌘V to move it. [Apple’s shortcuts](https://support.apple.com/en-us/102650) cover both. I’d keep an ordinary drop as Copy. Someone deliberately moving a large file could hold a modifier to move it in one step. An explicit Move would still require verifying the copy and the unchanged original. Should dragging between disks ever move a file? (1: Copy by default. Allow a modifier to request Move, as in Finder.; 2: Always copy on drop. Keep Move as a separate command.; 3: Always copy between disks. Leave removal to me as a second step.)
- 2026-12-28T13:08Z answered: option 1 (Copy by default. Allow a modifier to request Move, as in Finder.)
- 2026-12-28T15:38Z started: The owner chose “Copy by default. Allow a modifier to request Move, as in Finder.” Checking the existing limits on Move in D548 before recording the gesture.
- 2026-12-28T15:39Z D563 records the gesture separately from the verification and removal rules in D548. Removed Q541 from the open questions.
  - Both focused Files tests passed. A refused move left the original intact, created no destination and queued no copy. All 412 decision records match the index.
- 2026-12-28T15:39Z checked: Record the ordinary drop and whether a modifier can request a move, keeping the unverified transfer refusal in place.
- 2026-12-28T15:39Z done

## Result

D563 and the Files spec are on main in 75030b225. An ordinary drop on another disk requests Copy. Holding a modifier requests Move.

The existing refusal stays in place until Files can verify the copy and remove only the unchanged original. Both focused refusal tests passed.
