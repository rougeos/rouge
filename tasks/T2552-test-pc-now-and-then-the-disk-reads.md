---
id: T2552
title: Test PC: now and then the disk reads memory that it may not, and the kernel blocks it
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T06:17Z
---

## Goal

The kernel of the test PC says from time to time: "DMAR: [DMA Read NO_PASID] Request device ... SM: Present bit in first-level paging entry is clear". The device is the PC's own NVMe disk (KIOXIA BG6), not the graphics card.

Seen on 29 December on the twenty-second image: 3 times in this start, and 2, 0, 1 and 0 times in the four before it.

No harm was seen. No command of the disk ended with an error in the kernel's log, and every error counter of the file systems is 0.

It is a small task, for later. It moves up at once if a file system reports an error.

## Done when

- [ ] What is under way in the disk's driver at that moment is known (which command, and whether it ended with an error), or that it cannot be told without a kernel of our own
- [ ] Whether anything can be lost by it is answered, with how that was judged
- [ ] It is a known fault of the kernel or of the disk with its reference, or it is on the list of os/docs/upstream.md for the owner to decide
