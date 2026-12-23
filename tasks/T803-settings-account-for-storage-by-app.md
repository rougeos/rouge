---
id: T803
title: Settings — Account for storage by app, personal files and users
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T12:22Z
parent: T498
---

## Goal

Settings needs a trustworthy storage breakdown. Distinguish physical disk use, capacity available to the active account, large personal files, app programs, data, caches and retained data, shared runtimes, snapshots, Trash and system space.

Start with what the current platform can measure. Never expose another account’s contents. Indicate unknown, shared and inaccessible space. Keep cleanup and account changes separate.

## Done when

- [ ] Identify existing measurements and missing sources. State where physical and logical sizes differ and how to avoid double-counting shared blocks, account images and shared runtimes.
- [ ] Propose a least-access read-only interface and test on generated fixtures. Coordinate needed owner choices on visibility with Apps.

## Log

- 2026-12-23T12:22Z Coordinator: what was measured on the test PC today, and the first piece to build.
  - Reliable now, readable by the person: the size, used and free space of their own folder; each app's program size (2.7 GB of apps and runtimes read in 60 ms); their own files.
  - Not usable: the disk's own used and free. Free space is handed to a signed-in person in advance, so a nearly empty disk reads as full.
  - Runtimes are shared between apps: a line of their own, never divided. Each app's cache and tmp are parts of the file system of their own after T756, so a walk must not stop at them.
  - Other people: signed in, their folder's size less its free space; signed out, their folder's file. No folder is opened for it. Who may see it is asked in T805.
  - File history and the trash are not on the image yet: absent, not 0.
  - First piece: one read-only answer from the account service: what this account may still use, other people, the system, the reserve. After the full mark (T617) and the apps service (T807)
