---
id: T800
title: Files — Copy between open folders with progress and safe cancellation
status: in-progress
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T12:33Z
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
