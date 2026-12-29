---
id: T2629
title: Accounts: an open folder stays writable when the whole disk is filled past the reserve
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T15:41Z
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
