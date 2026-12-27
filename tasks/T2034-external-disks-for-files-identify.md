---
id: T2034
title: External disks for Files — Identify accessible volumes and safely eject a whole device
status: in-progress
owner: t2034-external-disks
area: os
created: 2026-12-27
updated: 2026-12-27T11:42Z
parent: T2031
---

## Goal

Files needs to list external storage available to the active account and request access to a volume. It must distinguish two volumes on one disk, reused names, reconnection, unavailable and read-only filesystems, and removal during use. T322 already exercises on-demand disk detection.

Please assess the existing disk service and session permissions with Kit. Provide a way to associate requests with one attachment, receive changes, and learn whether a whole disk can safely be removed. Keep internal disks and other accounts’ data out of this interface. Coordinate busy errors with T113 and T111.

## Done when

- [ ] Tell Apps and Kit which operations and access are available on the image, what changes for each attachment and how to handle an interrupted request.
- [ ] Demonstrate with disposable media that a busy or partly unmounted disk cannot report a successful eject and a stale request cannot target a replacement. Check removal and reconnect, including read-only media.

## Log

- 2026-12-27T11:42Z assigned: t2034-external-disks
- 2026-12-27T11:42Z Placed in the plan after the eleventh joint branch. What there is today: udisks is in the image and starts when a program asks (T322); the kernel has FAT, exFAT, NTFS, UDF and ISO 9660. An agent writes the page and tries it with disposable disks in a virtual machine; Apps and Kit see the page before anything is built.
- 2026-12-27T11:42Z started
