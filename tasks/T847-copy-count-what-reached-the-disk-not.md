---
id: T847
title: Copy: count what reached the disk, not only what was written
status: done
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T18:08Z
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

- [x] Measured on btrfs, on ext4 and on a slow volume, in the hosted fs-volumes step: the time of a plain copy and of one with the new count, and how long the last flush takes in each
- [x] The count is changed only if it costs at most about 5% and the last flush becomes short; otherwise the task ends with the numbers, and the README stays as it is
- [x] If it is changed: README, changes.md and the checks say what the count is of, and Files' coordinator is told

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
- 2026-12-23T15:42Z Read hosted run 51366511416, the second measurement, slow volumes included. Steps of 16 MiB, waited for a mebibyte at a time, against a plain copy (medians):
  - btrfs as a home is mounted, data that does not compress: 15% faster, last flush 578 ms before, 8 ms now.
  - btrfs, text: 2 to 3% slower, last flush 172 ms before, 9 ms now.
  - ext4: 6% faster, last flush 561 ms before, 1 ms now.
  - exFAT on a disk held to 20 MB/s (64 MiB, 3 rounds): 1% faster, last flush 3,384 ms before, 0 now.
  - ext4 held to 20 MB/s (64 MiB, 3 rounds): the same time, last flush 3,180 ms before, 2 ms now.
  - The count was ahead of the device by at most 0.3% of the file, 1.4% for text on btrfs. A plain copy's is ahead by all of it.
  - Steps of 8 MiB cost 6% on btrfs with text, of 4 MiB 10 to 11%: over the limit. So 16 MiB it is.
  - What 16 MiB costs: on the exFAT disk at 20 MB/s the count stood still for up to 1.6 s, 0.7 s with 8 MiB. A disk slowed by the kernel is not a real stick; none was measured.
  - By the task's rule the count is changed. The change is drafted on kit/t847-true-count, on top of T800's head; not compiled yet.
- 2026-12-23T15:42Z checked: Measured on btrfs, on ext4 and on a slow volume, in the hosted fs-volumes step: the time of a plain copy and of one with the new count, and how long the last flush takes in each
- 2026-12-23T15:43Z The change is written and pushed, f807f9749 on kit/t847-true-count, on top of T800's head; its first compile is hosted run 51372117597.
  - The copy has the system write each 16 MiB out, waits for the step before it a mebibyte at a time, and counts what it waited for. A write error met there is the copy's answer, since the system tells of it once.
  - On macOS, which has no such call, the count stays of what was written.
  - Checks: the exact count at each look, and a new one on a disk of its own in fs-volumes.sh that holds the count against the kernel's statistics of that disk.
  - README, changes.md and the types say what the count is of, and where it is not of the disk.
  - It lands after T800, not before.
- 2026-12-23T16:04Z Read the first half of hosted run 51372117597 at f807f9749, the change's first compile:
  - arm64: file checks 88 of 88 on btrfs and on ext4, with exFAT and FAT; the package's 60 of 60. macOS and the build are green.
  - The new check ran on a disk of its own: of a 40 MiB copy it counted 0, then 16 MiB, then all, and never more than that disk had written, with and without a hidden file.
  - Still going: one behavior part, then x86_64.
  - Not shown yet: that the checks catch a count that is wrong. A hosted job with five faults put in on purpose is written; it needs main merged into the branch, so it starts when this run has ended.
- 2026-12-23T16:06Z The apps coordinator asks to be told when this lands. Files already shows finalizing as a wait of its own (T797, T798), so it needs no change there for the new count.
- 2026-12-23T16:13Z Hosted run 51372117597 at f807f9749 ended in success: arm64 whole, and macOS with 57 passed and 3 skipped.
  - A correction: I wrote that x86_64 would follow in that run. It had no x86_64 part, because I started it without asking for one.
  - main is merged in, f8d46e84e; it changed nothing in the copy's code. Its own run, with x86_64, is 51378625743.
  - The five faults put in on purpose go on a hosted runner, gh-51378684871.
- 2026-12-23T16:19Z Read the hosted job gh-51378684871 at f8d46e84e (a trial, nothing lands on it): file checks 88 of 88, the copy's 30 times more without a failure, and each of the five faults caught.
  - Nothing is waited for, and a wait that ends too early: caught only by the new check on a disk of its own.
  - The call never used, the step just begun waited for, the last step not counted: caught by that one and by the check of the exact count.
  - Not shown: that a write error met while waiting is the copy's answer. It needs a disk that fails, and no check has one.
- 2026-12-23T16:19Z checked: The count is changed only if it costs at most about 5% and the last flush becomes short; otherwise the task ends with the numbers, and the README stays as it is
- 2026-12-23T16:19Z checked: If it is changed: README, changes.md and the checks say what the count is of, and Files' coordinator is told
- 2026-12-23T16:21Z From the apps coordinator (T911): the call at 0 bytes and the next one can come at the same moment, and a speed taken between the two was 800,000 MiB/s. The apps repair their meter. The README gets two lines: take a speed over a second or more. Committed, to be pushed when run 51378625743 has ended.
- 2026-12-23T16:27Z A weakness seen while reading the apps' speed meter (T911): with steps of 16 MiB the count stands still longer the slower the disk is.
  - Measured: up to 1.6 s at 20 MB/s on exFAT. At 5 MB/s it should be several seconds; that is worked out, not measured. A meter with a window of two seconds would then read 0 and jump.
  - A remedy: smaller steps once a step is seen to take long. At 20 MB/s steps of 4 MiB cost no time and stood still for 0.3 s.
  - The kit coordinator is asked whether that belongs in this task or in one after it. The count itself is right either way.
- 2026-12-23T16:32Z The kit coordinator's answer: this lands as it is; the smaller steps on a slow disk are a task of their own after it, started now.
- 2026-12-23T16:53Z T800 and T834 are on main, 21589fd5a. main is merged in here, locally: only this task's five files differ from main, and copy.rs is byte for byte the one that was tested. changes.md has an entry of its own for the count.
  - It is pushed when hosted run 51378625743 has ended; its x86_64 parts began at 16:50Z. The kit coordinator takes it into the next joint tree.
- 2026-12-23T17:11Z Ready to land: kit/t847-true-count at 4dca02af6, pushed; the head is sent to the kit coordinator for the next joint tree.
  - Hosted run 51378625743 at f8d46e84e ended in success on arm64, macOS and x86_64: file checks 88 of 88 on btrfs and on ext4 on both, the package's 60 of 60.
  - After that run came only main, merged in, and text in the README and changes.md. The copy's code and its checks are the tested ones.
- 2026-12-23T18:02Z On main, f8ba2233b, in the joint tree 171946f81, compared: the same files as the head I sent. The apps coordinator is told.
- 2026-12-23T18:08Z done

## Result

On main in f8ba2233b. A copy counts what reached the disk.
