---
id: T834
title: Move: refuse when another item has taken the name
status: done
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T16:54Z
---

## Goal

moveWithoutReplacing takes the item that is meant, as moveToTrash does, and answers otherItem when another one has taken its name.

Files asked for it (T814): between the choice and the move, another program can put a different file under the same name.

The comparison is made just before the rename, in the same native call. The system renames by name, so a very short window stays; the README says so. After T800.

## Done when

- [x] { item } on moveWithoutReplacing, optional; without it nothing changes
- [x] A test swaps the item before the call and reads otherItem, with both files where they were
- [x] The README names the window that stays

## Log

- 2026-12-23T13:41Z started
- 2026-12-23T13:41Z Written on kit/t834-move-item, on top of T800's branch; not compiled yet.
  - { item } is optional and compared just before the rename, in the same native call; another item answers otherItem and nothing moves.
  - The Trash's two moves now go through the same comparison. moveToTrash compares once more right before its move, so the time its record takes to reach the disk is no longer a window.
  - The types pass, the package's tests are skipped here without the native module. It is compiled with T800's next remote job.
- 2026-12-23T13:54Z The README says when the Trash compares the item: before the record is written and again right before the move, which the coordinator asked to keep. kit/t834-move-item is at 27f080f0c, not compiled yet.
- 2026-12-23T14:03Z Job 20261223-140252-4022 is in the remote line at 557195988: the first compile of the move's item and of the copy's, all file checks, and nine deliberate faults.
- 2026-12-23T14:07Z The coordinator started a hosted run of kit/t834-move-item at 557195988 on arm64, for T800 and T834 together: the first compile with the item. Nothing is pushed to the branch while it runs. Job 20261223-140252-4022 stays in the remote line for the deliberate faults and the repeats.
- 2026-12-23T14:32Z Hosted run 51351650545 at 557195988 (arm64 and macOS), the first compile of the copy's and the move's item, is read whole.
  - One check failed, twice: a copy to a folder that was removed, on ext4 (once in the container, once on the ext4 volume). Everything else passes, behaviour-2 and macOS included. On btrfs all 86 file checks pass.
  - The code was wrong, not the test. ext4 answers 'not permitted' when a file without a name is made in a removed folder (fs/ext4/ialloc.c), where every other call says that it is not there. An app would have told the person that they lack the permission.
  - Repaired in kit-core: on that answer the copy tries a file with a hidden name, which gets the real reason.
  - kit/t834-move-item holds it, with main merged, at 33db2df96. Its hosted run is 51356930423: arm64, macOS, then x86_64. Nothing is pushed while it goes.
- 2026-12-23T14:50Z On it again after tonight's stop. Hosted run 51356930423 at 33db2df96 was not stopped by it: the build, macOS, conformance and behavior parts 1 and 4 pass on arm64; unit-pictures and parts 2 and 3 are still going, x86_64 comes after them.
- 2026-12-23T14:51Z Remote job 20261223-140252-4022 passed at 557195988, the head before the repair for ext4.
  - kit-core's file checks: 86 of 86, six times in a row. The package's tests: 60 of 60, five times.
  - Eight deliberate faults in the core and one in the binding are each caught, and this time the job names the checks. Leaving out the item's comparison fails four checks for the move and the Trash, one for the copy; a binding that forgets the item fails the package's own check.
  - clippy: it is not installed on that machine. So the failure noted for the job before this one was that, and says nothing about the code. The code has not been read by clippy.
- 2026-12-23T14:56Z checked: { item } on moveWithoutReplacing, optional; without it nothing changes
- 2026-12-23T14:56Z checked: A test swaps the item before the call and reads otherItem, with both files where they were
- 2026-12-23T14:56Z checked: The README names the window that stays
- 2026-12-23T14:56Z Hosted run 51356930423 at 33db2df96: arm64 and macOS are green, every job. The move's item is refused and moved as it should on btrfs, ext4 and macOS. x86_64 is being built.
- 2026-12-23T15:08Z T834 now travels with T800's repair, on kit/t800-own-file at c2f135484 (hosted run 51364495556). kit/t834-move-item is not to be landed by itself.
- 2026-12-23T15:22Z Hosted run 51356930423 at 33db2df96 ended in success on arm64, macOS and x86_64: file checks 86 of 86 on btrfs and on ext4, the package's 60 of 60 on x86_64. The task lands with T800's repaired head, c2f135484, whose run 51364495556 is still going.
- 2026-12-23T16:04Z Hosted run 51364495556 at c2f135484, T800's repaired head with this task in it, ended in success on arm64, macOS and x86_64. It lands with T800.
- 2026-12-23T16:54Z done

## Result

On main with 829a6291c. Read by the coordinator: kit run 51380399829 (arm64 and macOS), desktop run 51382890128; the landed tree is the tested one.
