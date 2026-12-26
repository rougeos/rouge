---
id: T726
title: Files — Move one entry between two open folders without replacing anything
status: done
owner: t641-rename (kit agent)
area: kit
created: 2026-12-23
updated: 2026-12-23T12:47Z
parent: T641
---

## Goal

Extend the Kit operation used by Files in T641 to two already open directories. A person moves Work/Notes.txt to Archive/Notes.txt. If another writer claims the destination during that move, leave both files intact.

This is a reusable file operation within existing access. It does not set Trash policy or grant any access. T723 still owns the policy choice.

## Done when

- [x] Accept exact entry names including Linux bytes. Preserve the current single-directory operation. Distinguish an occupied destination, another volume, a missing source and unsupported operation. Never fall back to replacement or copy and delete.
- [x] Check a regular file, a folder, a concurrent collision and exact byte names with generated data on Linux. Include a cross-volume refusal where available.
- [x] Verify the change on both architectures and tell Apps the interface, results and landed revision.

## Log

- 2026-12-23T10:31Z The interface is proposed to the kit coordinator and the apps side, before any code: moveWithoutReplacing(from, to), each a folder held open and one entry's name. The rename within one folder stays as it is.
  - It answers moved, exists, missing, otherVolume, intoItself, unsupported, invalidName or failed, and never copies and deletes.
  - intoItself is added to the task's list: Linux gives a folder moved into itself the same code as a file system that does not take the flag.
  - Its place in the order is the kit coordinator's; nothing starts before T690 has landed.
- 2026-12-23T10:32Z started: The kit coordinator says to start now, on top of T690's head (dd484193a), on the branch kit/t726-move-between. The hosted run checks it, not a remote job.
- 2026-12-23T10:37Z Written and pushed: kit/t726-move-between at 8ec34cacb, on top of T690's head (dd484193a); 18 files, 890 lines added, 106 removed. It merges with main without a conflict. The workflow file is not changed.
  - Checked so far: the types only. No Rust of it has been compiled and no check of it has run; the 32 checks of the package are skipped here for want of a native module. The hosted run is the first to compile it.
  - The checks: 11 in Rust and 11 in the package, with 4,000 and 1,000 moves against another writer of the same name, a folder into itself and below, a removed destination, names that are not text, and another volume (/dev/shm, on Linux only).
  - Not covered by any check: two btrfs subvolumes, two mounts of one disk, a real network share, and another volume on a Mac.
- 2026-12-23T10:38Z The kit coordinator started a hosted run of this branch alone, at 8ec34cacb: run 51311487014, on arm64, x86_64 and macOS. It is the first compile. Nothing is pushed until it has been read.
- 2026-12-23T11:09Z T690 is on main. The kit coordinator asked for a small correction of it here: a document withdrawn between the look and the open now answers missing, where it said ENOSYS (which means no /proc). It has a check of its own.
  - Committed in the worktree only. It is pushed after run 51311487014 has been read, and is neither compiled nor run.
- 2026-12-23T11:15Z Run 51311487014 at 8ec34cacb, read so far: arm64 and macOS are green, x86_64 is still running.
  - macos.fs passes on a Mac: 30 pass, 0 fail, 2 skipped (names that are not UTF-8, and another volume). A folder into itself answers intoItself there, and a removed destination ENOENT, as expected.
  - arm64: the 11 checks of the move in Rust pass, the one of another volume included. In the package, 1,000 moves against another writer: 484 moved, 516 found the name taken, none replaced.
  - Main is merged in the worktree (only this task's files differ from it), with the correction to the open. Not pushed: that waits for the end of the run.
- 2026-12-23T11:27Z Run 51311487014 at 8ec34cacb passed on every job: arm64, x86_64 and macOS. The move's 11 Rust checks and the package's pass on both processors; of 1,000 moves against another writer on each system, none replaced.
  - Pushed: 1d50f40bd, with main merged and the correction to the open. That correction is not compiled yet: it is for the joint run with T727, which the kit coordinator starts.
- 2026-12-23T11:27Z checked: Accept exact entry names including Linux bytes. Preserve the current single-directory operation. Distinguish an occupied destination, another volume, a missing source and unsupported operation. Never fall back to replacement or copy and delete.
- 2026-12-23T11:27Z checked: Check a regular file, a folder, a concurrent collision and exact byte names with generated data on Linux. Include a cross-volume refusal where available.
- 2026-12-23T12:31Z The joint run 51322407810 passed on both architectures, macOS with it: the last fix (a removed destination folder told apart from a missing entry) is compiled and checked there for the first time. Landing is the coordinator's.
- 2026-12-23T12:47Z checked: Verify the change on both architectures and tell Apps the interface, results and landed revision.
- 2026-12-23T12:47Z done

## Result

On main as 65b18af5a: moveWithoutReplacing moves one entry between two open folders and never replaces, copies or follows a link out. Read green on arm64 and x86_64; the apps coordinator has the interface and the revision.
