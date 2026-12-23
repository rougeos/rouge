---
id: T834
title: Move: refuse when another item has taken the name
status: in-progress
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T13:41Z
---

## Goal

moveWithoutReplacing takes the item that is meant, as moveToTrash does, and answers otherItem when another one has taken its name.

Files asked for it (T814): between the choice and the move, another program can put a different file under the same name.

The comparison is made just before the rename, in the same native call. The system renames by name, so a very short window stays; the README says so. After T800.

## Done when

- [ ] { item } on moveWithoutReplacing, optional; without it nothing changes
- [ ] A test swaps the item before the call and reads otherItem, with both files where they were
- [ ] The README names the window that stays

## Log

- 2026-12-23T13:41Z started
- 2026-12-23T13:41Z Written on kit/t834-move-item, on top of T800's branch; not compiled yet.
  - { item } is optional and compared just before the rename, in the same native call; another item answers otherItem and nothing moves.
  - The Trash's two moves now go through the same comparison. moveToTrash compares once more right before its move, so the time its record takes to reach the disk is no longer a window.
  - The types pass, the package's tests are skipped here without the native module. It is compiled with T800's next remote job.
