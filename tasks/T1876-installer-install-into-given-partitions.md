---
id: T1876
title: Installer: install into given partitions, also on a disk with 4096-byte sectors
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T00:50Z
parent: T1619
---

## Goal

The installer's engine installs into partitions it is given, on a disk that holds another system, and leaves the rest of that disk as it was.

The first user is a Mac that keeps macOS: its disk has 4096-byte sectors, which the engine refuses today.

It comes before the rest of T1619 because the Mac's first installation on its own disk waits for it (asked by mac-coordinator, 2026-12-27). Making room beside Windows stays in T1619.

## Done when

- [ ] The engine takes the start-up partition and the root partition by their unique ids, checks what they are, and never writes the disk's partition table
- [ ] A start-up partition that already holds files keeps them, and a second one on the disk is not touched
- [ ] Disks with 4096-byte sectors work, whole and into given partitions
- [ ] A test on a disk with 4096-byte sectors and another system's partitions: every byte outside the given partitions is the same afterwards, the system starts, and an update and a way back work
- [ ] A power cut at each step leaves the other system whole and the given partitions recognized as unfinished

## Log

- 2026-12-27T00:48Z started
- 2026-12-27T00:50Z Settled by the coordinators: a disk with a second start-up partition is refused before anything is written, and bootc stays unpatched. The Mac's disk has only ours, with its early boot files already on it. The second one stays for the piece beside Windows (T1619).
