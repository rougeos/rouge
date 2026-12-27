---
id: T1931
title: Files — Should dragging to another disk ever move the original?
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T02:57Z
blocked: waiting for the owner's answer
waiting: the owner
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

## Done when

- [ ] Record the ordinary drop and whether a modifier can request a move, keeping the unverified transfer refusal in place.

## Log

- 2026-12-27T02:57Z asked: Finder copies when you drag to a different disk. Holding ⌘ during the drag moves the file. It also offers ⌘C followed by ⌥⌘V to move it. [Apple’s shortcuts](https://support.apple.com/en-us/102650) cover both. I’d keep an ordinary drop as Copy. Someone deliberately moving a large file could hold a modifier to move it in one step. An explicit Move would still require verifying the copy and the unchanged original. Should dragging between disks ever move a file? (1: Copy by default. Allow a modifier to request Move, as in Finder.; 2: Always copy on drop. Keep Move as a separate command.; 3: Always copy between disks. Leave removal to me as a second step.)
