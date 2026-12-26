---
id: T800
title: Files — Copy between open folders with progress and safe cancellation
status: done
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T16:54Z
parent: T797
---

## Goal

Files needs byte progress for copy and move dialogs. T726 and T727 cover a fast same-volume rename. For copying, start with generated local files, exact names and two already open directories. Keep the UI responsive.

Propose the smallest cancellable Kit operation. Detect conflicts, preserve existing destinations and distinguish bytes written from the final commit. Leave any source deletion for a separate move decision.

## Done when

- [x] Report completed bytes, total if known, final success and failure. Check interruption, unsupported entries, conflict, partial writes and source changes.
- [x] Agree with Apps on what can be shown safely and measure progress overhead on generated data. No new access or privileged service.

## Log

- 2026-12-23T12:18Z assigned: t641-rename
- 2026-12-23T12:32Z started
- 2026-12-23T12:32Z The shape is with the Files side for agreement, then goes to the coordinator, before any code. One file between two open folders.
  - The data goes to a file without a name, is written to the disk, then gets its name in one call that never replaces. A crash leaves nothing over.
  - Read in the source of Linux 7.4: btrfs, ext4, XFS and the memory file system have such files. FAT and exFAT do not, but take the rename that never replaces, so a hidden partial file serves there.
  - Progress is to count what reached the disk, not what waits in memory. What that costs has to be measured.
  - Its phases and counts are those of the meter in T798.
- 2026-12-23T12:33Z Agreed with the Files side; the design is with the coordinator, no code yet.
  - One regular file is enough for the first round. A folder would be the next task.
  - Added for the conflict dialog: a taken name is answered with both sizes.
  - A source that changed leaves nothing, and Files offers a new try.
- 2026-12-23T12:33Z The apps' coordinator agrees to the shape for one regular file. Settled with it:
  - A streamed copy first reports zero bytes copied, and its last count comes before the finalizing phase.
  - The result decides how it ended, also after a cancel.
  - The sizes for a taken name are optional: given when the first look has them, left out when the name is taken only at the end.
  - Folders, deleting the source, extended attributes and sparse files are follow-ups of their own.
  - The design still waits for the kit coordinator's word; no code yet.
- 2026-12-23T12:36Z The coordinator accepted the design (a message between agents), with three remarks:
  - If counting what reached the disk costs more than about 5% of the copy, or is not true on btrfs, the count is of what was written, and the finalizing phase carries the wait.
  - Holes in sparse files are a second step, a task of its own.
  - A volume that fills up is a result of its own, noSpace, with the side.
  - The code starts after T784.
- 2026-12-23T12:42Z Written on its own branch over T784's, committed in the worktree only, not compiled: the copy in the core with 16 checks, the Node binding on a thread of its own, the package with 9 tests.
  - The order of the progress readings is checked against a made-up module: zero first, the last count, then finalizing, also for a copy faster than the timer.
  - The measurement of what counting the disk's bytes costs goes with the next remote job.
- 2026-12-23T13:31Z T814 found a gap before the worker starts. Start a copy of A, wait in the queue or at Keep Both, then put a different regular file at A before the copy opens it. The opened file can pass size and time checks even though the user selected the other file. Can T800 check an expected identity on its opened source? T794 and T784 have related checks.
- 2026-12-23T13:37Z The item that is meant, as the coordinator decided: copyWithoutReplacing takes { item } and answers otherItem. The identity is read from the file it has opened, so what is copied is what was compared, and no window is left. Pushed on kit/t800-copy; not compiled yet.
  - On macOS an open file gives the same identity as its name did, also once another file has the name (tried on this Mac with made-up files).
  - Remote job 20261223-125907-3f5e is third in the line, for the commit before this and before the btrfs repair.
- 2026-12-23T14:03Z The copy compiled at the first try, on the remote build machine (job 20261223-125907-3f5e, at ccd9b10db).
  - kit-core's file operations: 82 of 82, six times in a row. The package's tests: 58 of 58, five times.
  - Six deliberate faults each made the checks fail. The job did not print which check failed, so the next one repeats them with the names.
  - clippy failed there and the job did not keep the reason. Kit's own runs do not use it.
  - What the count is of: it stays what was written, and the phase finalizing carries the wait for the disk.
  - The measurement could not decide. Its two folders are on file systems where the way of counting tells nothing: on the container's own the last flush was not shorter with it, and on the shared one everything is on the disk at once. Neither is btrfs on a slow disk.
  - So the rule's safe side holds. The README and changes.md say it, and that finalizing is to be shown as a wait: on a slow stick it can be minutes.
  - Heads: kit/t800-copy at ee29e8690. The item option is compiled in job 20261223-140252-4022, with T834.
- 2026-12-23T14:32Z Hosted run 51351650545 at 557195988 (arm64 and macOS), the first compile of the copy's and the move's item, is read whole.
  - One check failed, twice: a copy to a folder that was removed, on ext4 (once in the container, once on the ext4 volume). Everything else passes, behaviour-2 and macOS included. On btrfs all 86 file checks pass.
  - The code was wrong, not the test. ext4 answers 'not permitted' when a file without a name is made in a removed folder (fs/ext4/ialloc.c), where every other call says that it is not there. An app would have told the person that they lack the permission.
  - Repaired in kit-core: on that answer the copy tries a file with a hidden name, which gets the real reason.
  - Pushed: kit/t800-copy at 2f132be84.
- 2026-12-23T14:51Z Remote job 20261223-140252-4022 passed at 557195988, the head before the repair for ext4.
  - kit-core's file checks: 86 of 86, six times in a row. The package's tests: 60 of 60, five times.
  - Eight deliberate faults in the core and one in the binding are each caught, and this time the job names the checks. Leaving out the item's comparison fails four checks for the move and the Trash, one for the copy; a binding that forgets the item fails the package's own check.
  - clippy: it is not installed on that machine. So the failure noted for the job before this one was that, and says nothing about the code. The code has not been read by clippy.
- 2026-12-23T14:56Z checked: Report completed bytes, total if known, final success and failure. Check interruption, unsupported entries, conflict, partial writes and source changes.
- 2026-12-23T14:56Z Hosted run 51356930423 at 33db2df96: arm64 and macOS are green, every job. The repair for ext4 holds, in the container and on the ext4 volume: 86 of 86 file checks there and on btrfs. x86_64 is being built.
  - Not measured yet, of this task's list: what showing the progress costs. A small remote job for it is next.
- 2026-12-23T15:03Z checked: Agree with Apps on what can be shown safely and measure progress overhead on generated data. No new access or privileged service.
- 2026-12-23T15:03Z What showing the progress costs: nothing that can be measured. Remote job 20261223-145631-c808, at 33db2df96.
  - 192 MiB copied in memory, 200 rounds, with and without onProgress by turns: 33.6 ms against 33.7 ms, 1.4% faster by rounds, which is noise. Three calls a copy, so far more often than the ten a second of a long copy.
  - The job then ended with an error of its own script, not of the copy: in the container's temporary folder the copy shared its data at once, and the script expected a written one. So there is no figure from a disk, only from memory, where a cost would show most.
  - What Files shows is agreed with Apps' coordinator: finalizing is a wait without an end in sight, no speed or time in it (T797).
- 2026-12-23T15:04Z Apps review of a870cf48c found that a changed named partial could be mistaken for the file being copied on publication or cleanup. Requested a safe refusal or operation tied to the same item. This blocks live Files use of that fallback.
- 2026-12-23T15:06Z Held from landing with T834: on a volume where a file cannot be without a name (exFAT, FAT, macOS) the unfinished copy is published and removed by name alone. Found by the apps' coordinator; the repair and its run come first.
- 2026-12-23T15:08Z A fault found by the apps' review, and repaired: where an unfinished copy needs a hidden name (FAT, exFAT, macOS), that name alone decided what got the copy's name at the end and what was removed on a refusal. Another program's file put in its place would have been published as the copy, or removed.
  - Now the hidden name must still lead to the file that is open. If not, the copy fails, with ENOENT on the side of the destination, and the other item stays as it is.
  - On btrfs, ext4 and XFS this could not happen: an unfinished copy has no name there.
  - A look and a rename are two calls, so a change in the very short time between them is not noticed; the README says so. The coordinator keeps this path: a copy to a USB stick has to work.
  - New checks: the hidden file replaced, removed and renamed during a copy, each with the copy finished and with it canceled, in the temporary folder and on exFAT and FAT.
  - Head: kit/t800-own-file at c2f135484, with main and T834 in it. Hosted run 51364495556 (arm64, macOS, then x86_64); remote job 20261223-150626-ee65 leaves each look out on purpose.
- 2026-12-23T15:22Z Read hosted run 51356930423 at 33db2df96 to its end: success on arm64, macOS and x86_64. It is the head before the repair of the hidden file, so it is not the one to land.
  - x86_64, its first compile there: file checks 86 of 86 on btrfs and on ext4, with exFAT and FAT; the package's 60 of 60, none skipped.
  - The repaired head c2f135484 has its own run, 51364495556, still going: arm64 build and macOS are green so far.
- 2026-12-23T15:32Z The repaired head c2f135484, hosted run 51364495556, first half read:
  - arm64: file checks 87 of 87 on btrfs and on ext4, with exFAT and FAT mounted. The new one is among them: a hidden file that another program replaced, removed or renamed is neither given the copy's name nor removed.
  - The package's own tests: 60 of 60 on arm64; on macOS 57 passed and 3 skipped.
  - Not run on macOS: that new check. It is one of the core's, and the macOS part runs only the package's tests. macOS does take the way with the hidden file, so there the repair is shown only not to break an ordinary copy.
  - Still going: one behavior part on arm64, then x86_64.
  - The repeats with the deliberate faults, on the build machine, were third in line at 15:32Z.
- 2026-12-23T15:36Z Read build machine job 20261223-150626-ee65 (at 84849d11e, whose file operations of the core are those of c2f135484, compared): passed.
  - File checks 87 of 87, and the copy's checks 30 times more without a failure.
  - The new check catches both faults it is for, each by its name: the hidden file given the copy's name without a look, and removed without a look.
  - A third fault, a hidden file that is never found, fails nine checks.
- 2026-12-23T16:04Z Hosted run 51364495556 at c2f135484 ended in success on arm64, macOS and x86_64. One line of the README comes after it, 21b54066a.
  - x86_64: file checks 87 of 87 on btrfs and on ext4, with exFAT and FAT; the package's 60 of 60.
  - arm64 the same counts; macOS 57 passed, 3 skipped.
  - The check of the changed hidden file passes on both architectures and catches both faults it is for (build machine job 20261223-150626-ee65). It does not run on macOS.
- 2026-12-23T16:06Z The apps coordinator read both unit logs of run 51364495556 and confirms the repair of the hidden file, which was their finding.
- 2026-12-23T16:54Z done

## Result

On main with 829a6291c. Read by the coordinator: kit run 51380399829 (arm64 and macOS), desktop run 51382890128; the landed tree is the tested one.
