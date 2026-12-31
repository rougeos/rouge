---
id: T2785
title: Swap files of our own on the main partition, encrypted, as macOS does it
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T00:54Z
parent: T086
---

## Goal

Swap files on the main partition that are made as they are needed, encrypted by the part of Linux that writes memory out, with a key that exists only until the computer is turned off. Nothing is set aside on the disk, and a computer that gets more memory just makes more files.

The owner, 2026-12-30, on T2670: "Ok. Let's try to make it happen then, we can do it!!" and "Go for custom system implementation then, matching macOS. You can do some testing in VM of course."

A trial first, in virtual machines only. Hibernation is its other half (T2713).

## Done when

- [x] A design is written down: where the memory is encrypted, with which key, how files on the main partition grow and shrink, what happens when the disk is full, and how it works together with compressed memory, the memory guard and hibernation
- [ ] A prototype runs in a virtual machine with 4 KiB and with 16 KiB pages: swap files on the main partition, and nothing readable in them on the disk
- [ ] It never stands still or loses data with memory and disk both full, and with files being added and removed under load
- [ ] Compared with the partition: speed, and how many apps fit (with T2780's way of measuring)
- [ ] The size of the change to Linux is counted, and both outside readers have read it

## Log

- 2026-12-30T11:27Z started
- 2026-12-30T11:27Z Design first: reading Linux's swap code and the file system's side of swap files. Small experiments later.
- 2026-12-30T13:42Z A first try of encrypted swap in a virtual machine: nothing readable on the disk, but two runs read back wrong data. A comparison without encryption runs now, to find the cause.
- 2026-12-30T14:13Z Design written. A throwaway version in virtual machines, 4 and 16 KiB pages: swap files on the main partition, encrypted by Linux, nothing readable on the disk. Speed, a full disk and real hardware are not tried yet.
- 2026-12-30T14:13Z To the entry about wrong data: it showed without our change too, so it is not from the encryption. With other emulated processors everything read back right.
- 2026-12-30T14:13Z checked: A design is written down: where the memory is encrypted, with which key, how files on the main partition grow and shrink, what happens when the disk is full, and how it works together with compressed memory, the memory guard and hibernation
- 2026-12-30T14:13Z Design read and accepted by the coordinator. Swap files on the main partition, encrypted by Linux on their way to the disk with a key that is never stored; compressed memory stays in front; a small service makes and removes the files.
  - A throwaway version ran in virtual machines with 4 and 16 KiB pages: every page came back right, and none of the programs' memory could be read on the disk.
  - What macOS has and Linux 7.4 does not: writing the blocks compressed. So about two to three times as much is written for the same memory.
  - Next: a real prototype of the encryption with the tests that would show it wrong, then the measurement (T2780), then both outside readers.
- 2026-12-30T14:14Z started
- 2026-12-30T20:40Z Prototype of stage 1: a kernel patch for encrypting swap areas and its trial are committed on the work branch, not wired into the image.
- 2026-12-30T20:40Z Virtual machine trials pass with 4 and 16 KiB pages; one short emulated round on x86_64. Not tried on real hardware.
- 2026-12-30T20:54Z The first prototype works in virtual machines: with it on, nothing readable reached the disk and no data was wrong, also when memory or the disk ran out, under faults and after a power cut.
  - Reading single pages back is slower than it should be. The likely cause is a wait and not the encryption itself; that is measured next, before the two outside readings.
- 2026-12-30T21:19Z Measuring where the read-back time goes: the trial build waits its turn on the shared build machine.
- 2026-12-31T00:44Z Swap read-back: the lost time was mostly two wake-ups between processors; decrypting single-page reads where they complete brings a virtual machine's page-at-a-time rate close to clear. Committed on the work branch; a prompt for the outside readers is ready.
- 2026-12-31T00:45Z Coordinator: the encrypted swap reads back nearly as fast as one in clear, in a virtual machine with 16 KiB pages: single pages 278 against 303 MiB/s in order (155 before the repair), and level when scattered. Large reads in order are still slower, 989 against 1516.
  - Most of the time had gone into waking a second processor, not into the encryption.
  - Both outside readings have begun. Not known yet: how much of it holds on a real M1, which is measured there.
- 2026-12-31T00:54Z Coordinator: both outside readings are in and judged. Neither found a way for readable pages to reach the disk. The review points are being repaired, and the fault tests are repeated on the final version.
