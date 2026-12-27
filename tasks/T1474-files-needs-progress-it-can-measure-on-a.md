---
id: T1474
title: Files needs progress it can measure on a busy Home volume
status: done
owner: coordinator
area: kit
created: 2026-12-24
updated: 2026-12-26T20:57Z
parent: T1471
---

## Goal

T1471 copied two generated 96 and 128 MiB files from tmpfs into a disposable arm64 account on btrfs. The virtual disk was limited to 10 MiB/s. Kit 076c9059f reported 96 MiB and 82 MiB within 101 ms. The first copy then spent 19.685 s in finalization. Both finished intact after 22.889 s overall.

Of 225 timer ticks, 176 measured zero and 49 had too little information for a rate. The only positive rate lasted 0.126 ms. Files cannot infer activity between reports. This blocks the rates requested in T797 on this path.

## Done when

- [x] Compare the native completed byte count, range waits, final sync and callbacks with actual write timing on a controlled Home volume. Identify which layer accounts for the discrepancy and how this differs from the T847 and T914 trials.
- [x] Give Files useful progress during the copy or an explicit indication that only buffered counts are available. Preserve final confirmation, source safety, cancellation and the cheap shared copy path. Report what a rate may honestly describe and check the real service again.

## Log

- 2026-12-24T18:07Z Likely cause, read in the code and not proven yet: a person's Home is a file on the disk behind a loop device that has no direct I/O. What our copy waits for is then only in the memory of the disk outside, and the last flush alone waits for the disk itself.
  - Our count is true on an ordinary disk (T847, T914): exFAT and ext4 at 5 and 20 MB a second, and it stands still for at most 0.41 s there. A slow disk behind such a device was never measured, only fast btrfs.
  - Handed to the OS side as T1482. Nothing to change in Files: no rate can be told honestly from these counts.
- 2026-12-24T18:07Z blocked: Waits for the OS side's trial of the folder's loop device with direct I/O (T1482). If it stays as it is, Kit says plainly that its counts in Home are of what is in memory.
- 2026-12-24T18:47Z Kit coordinator: the OS side has measured and decided (T1482): a person's folder gets direct I/O, built after T1305.
  - From then on a copy's count is of what is on the disk. On a disk held to 10 MB a second, 128 MiB are told as done after 12.7 s, not after 0.26 s; the whole job takes 13 s either way.
  - It is still no promise that the bytes survive a power cut: only fsync or syncfs says that.
  - First reads of many small files one after another get slower (6,000 files of 16 KiB on a hosted computer: 0.4 s becomes 1.5; four at a time 0.24 becomes 0.42). To check here: which of our parts read many small files in a row.
  - Left when it is in an image: the copy in Files on a slow disk, its count and its Stop.
- 2026-12-26T20:57Z checked: Compare the native completed byte count, range waits, final sync and callbacks with actual write timing on a controlled Home volume. Identify which layer accounts for the discrepancy and how this differs from the T847 and T914 trials.
- 2026-12-26T20:57Z checked: Give Files useful progress during the copy or an explicit indication that only buffered counts are available. Preserve final confirmation, source safety, cancellation and the cheap shared copy path. Report what a rate may honestly describe and check the real service again.
- 2026-12-26T20:57Z done

## Result

The counts that Files gets while it copies in Home now say what the disk did.
  - The cause was the base's: a person's folder was written through a second memory of the disk, so only the last step waited. With direct writes (T1482) the same trial at the same 10 MiB a second was repeated on the test image by the apps' coordinator (T1785).
  - Readings with a speed: 205 of 225, where it was 0. Two copies ran at 4.2 and 5.6 MiB a second, together 9.8. The last step took 0.02 and 0.6 s, where it was 19.7 and 3.0.
  - The longest wait between two advances is 2.4 s. A speed says how fast the copy goes, never that the data is safe already.
