---
id: T847
title: Copy: count what reached the disk, not only what was written
status: queued
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T14:04Z
parent: T800
---

## Goal

The progress of a copy counts the bytes that were written. The system can still hold much of them in memory, so on a slow stick a copy is at 100% in seconds and then waits for the disk for minutes.

Until this is settled, that wait is the phase finalizing, and Files shows it as a wait without an end in sight (T800, T797). This task finds out whether the count can be of what reached the disk instead.

The way to try: start the writing of each step of some megabytes, and wait for the step before (sync_file_range).

What was measured for T800, on the remote build machine, 384 MB a copy, seven rounds, medians. It could not decide:

- On the container's own file system: plain 232 ms, steps of 4 MiB 159 ms, of 8 MiB 317 ms, of 32 MiB 193 ms. The same copy took from 60 to 3,684 ms, so the differences are noise. The last flush was 68% of a plain copy, and 73 to 94% with steps: it did not get shorter.
- On the shared folder: 1 to 3% slower with steps. The last flush is 3 to 5% there either way, so there is nothing to gain.
- Neither is btrfs, which a person's home is, nor a slow disk.

After T800 has landed.

## Done when

- [ ] Measured on btrfs, on ext4 and on a slow volume, in the hosted fs-volumes step: the time of a plain copy and of one with the new count, and how long the last flush takes in each
- [ ] The count is changed only if it costs at most about 5% and the last flush becomes short; otherwise the task ends with the numbers, and the README stays as it is
- [ ] If it is changed: README, changes.md and the checks say what the count is of, and Files' coordinator is told
