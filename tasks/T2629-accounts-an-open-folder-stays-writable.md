---
id: T2629
title: Accounts: an open folder stays writable when the whole disk is filled past the reserve
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T16:17Z
---

## Goal

When the disk is filled to its last byte, the reserve included, an open folder must keep what it has accepted.

Seen once on main's run of image 25 (52522842964, stress part C), and not in image 27's run of the same test: after a program of the system's had filled data and bookkeeping, a write into the folder's own set-aside room failed. The folder's file system turned read-only, and the sign-out said that data may be lost. The files the test knew were all there at the next sign-in.

A person cannot fill the reserve; only the system itself can. So it is rare, but it is about people's files.

To find out first: whether a write into room that is already set aside can need new bookkeeping on the outer file system, and how much has to be kept free for it.

## Log

- 2026-12-29T14:58Z started
- 2026-12-29T14:58Z Reading what the test did, then a trial on a loop image; no code before the page is read.
- 2026-12-29T15:41Z Reproduced on a loop image: writes into set-aside room that was never written fail on a full disk, writes into written room do not. A page with the proposed repair is ready to be read.
- 2026-12-29T16:17Z Reproduced: on a disk filled to the last byte, writing into room that was set aside but never written fails after about 21,000 scattered writes. Writing over what was written before never fails.
  - Only a program of the system's own can fill the disk that far; people's folders have their limits.
  - Proposed: the account service keeps some bookkeeping room and lets it go when the disk has none left. It costs up to 512 MB of disk and about 80 lines.
  - Decided: it is built after image 30, once a trial with an encrypted folder on a disk of real size has shown the same.
