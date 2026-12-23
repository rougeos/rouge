---
id: T847
title: Copy: count what reached the disk, not only what was written
status: in-progress
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T15:17Z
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

## Log

- 2026-12-23T14:51Z started
- 2026-12-23T14:51Z Started with the measurement alone, on a branch of its own: a plain copy against one that waits for each step, on btrfs, ext4 and a volume made slow on purpose. No code of the copy is changed before the numbers are read.
- 2026-12-23T14:53Z The measurement is written and its hosted run goes: 51361377589, on kit/t847-disk-count at 0952aca68. That branch is not to land.
  - A finding before the numbers: a person's home is btrfs with compress=zstd:1, and btrfs compresses in the background. Waiting for a part of a file could then return before that part is on the disk. So the count is held against what the device itself says it has written.
  - Volumes: btrfs with the home's compression, with data that compresses and data that does not; ext4; exFAT on a disk the kernel holds to 20 MB/s; ext4 held to the same speed.
  - Read for each: the time against a plain copy, the last flush, how long the count stands still, and how far it is ahead of the device.
- 2026-12-23T15:03Z A correction of this task's text: the container's own folder in the first measurement does lie over a file system that shares data, so 'neither is btrfs' was not known.
  - Its numbers still say nothing, for another reason. Through a container's layered file system (overlayfs) the call does nothing: it looks for the file's pages in the layer's own mapping, which holds none (fs/sync.c and fs/overlayfs/inode.c, Linux 7.4). That is why the last flush did not get shorter there.
  - The hosted run measures on the mounted volumes themselves, not through that layer. An app in a container that copies to such a folder would keep the wait at the end, whatever is decided here.
- 2026-12-23T15:17Z Read hosted run 51361377589, the measurement alone (192 MiB a copy, medians of 11 to 18 rounds, disks written past the runner's memory). A copy that starts the writing of each step and waits for the step before it, against a plain one:
  - btrfs as a person's home is mounted, data that does not compress: plain 631 ms, of it 555 ms the last flush. Steps of 4 MiB: 552 ms, 13% faster, last flush 20 ms. Of 16 MiB: 12% faster, 42 ms.
  - btrfs, text: plain 195 ms, last flush 121 ms. Steps of 4 MiB 10% slower, of 16 MiB 4% slower; last flush 3 to 4 ms.
  - ext4: plain 574 ms, last flush 541 ms. Steps of 4 or 16 MiB: 5% faster, last flush 11 and 41 ms.
  - The count was never ahead of the device with data that does not compress. A plain copy's is ahead by the whole file.
  - For compressed data this first form could not judge the count.
  - The slow volumes were not measured: a fault of the script, which looked for the slow disk under another name.
  - A second run follows: the slow volumes, compressed data judged, and a form that waits a mebibyte at a time, so that the count moves evenly on a slow stick. The rest of the first run is not needed; the new one takes its place.
