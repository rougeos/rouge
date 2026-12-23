---
id: T800
title: Files — Copy between open folders with progress and safe cancellation
status: in-progress
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T14:03Z
parent: T797
---

## Goal

Files needs byte progress for copy and move dialogs. T726 and T727 cover a fast same-volume rename. For copying, start with generated local files, exact names and two already open directories. Keep the UI responsive.

Propose the smallest cancellable Kit operation. Detect conflicts, preserve existing destinations and distinguish bytes written from the final commit. Leave any source deletion for a separate move decision.

## Done when

- [ ] Report completed bytes, total if known, final success and failure. Check interruption, unsupported entries, conflict, partial writes and source changes.
- [ ] Agree with Apps on what can be shown safely and measure progress overhead on generated data. No new access or privileged service.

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
