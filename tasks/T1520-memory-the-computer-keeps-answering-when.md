---
id: T1520
title: Memory: the computer keeps answering when what fills it does not compress
status: queued
owner: t1308-guard
area: os
created: 2026-12-25
updated: 2026-12-25T02:49Z
parent: T1308
---

## Goal

When an app fills the memory with data that does not compress (pictures, video, encrypted files), a computer with 8 GB must go on answering, and the memory guard must come in time.

Compressed memory helps with data that compresses. For the rest it frees nothing, and the readings the guard judges by look healthy until late.

Found by the trials of T1308. It has to be settled before pausing is switched on; it does not hold up the guard's landing, which only writes to the journal.

## Done when

- [ ] Which part comes late is known from a measurement: the guard's own turn, its reading, or the kernel's
- [ ] The trials' cases on 8 GB, each three times: the pause comes and nothing is ended, or it is said plainly which case stays with the kernel
- [ ] The healthy loads of T1308 are never paused with the change in
- [ ] The largest stall of a program in the session is measured before and after, on 4, 8 and 16 GB
