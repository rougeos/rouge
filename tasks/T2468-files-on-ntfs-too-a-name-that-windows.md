---
id: T2468
title: Files: on NTFS too, a name that Windows does not allow is refused with its reason
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T20:36Z
parent: T2459
---

## Goal

On FAT and exFAT sticks the kernel refuses names such as `what?.txt`, and the library's rule (`is_refused` in `kit/crates/core/src/fs.rs`) turns that into "invalid name", so that Files can explain it (T2419).

On NTFS the kernel takes such names. Windows then cannot open, rename or delete the file in the usual way.

The kernel's driver has an option that refuses them. It is not set (T2459): an app that saves over an old file with such a name would lose the old file.

So the rule belongs into the library: NTFS beside the two, before the kernel is asked.

What Windows does not allow: `* ? < > | : " \`, characters below the space, a dot or a space at the end, and the names of old devices, also with an ending.

Small, and nothing waits for it.

## Done when

- [ ] In a folder on an NTFS volume, a new file, a new folder and a rename to a name that Windows does not allow end as an invalid name, as on FAT and exFAT
- [ ] The names of old devices are among them on NTFS (CON, con.txt, COM1 to COM9, LPT1 to LPT9, NUL, AUX, PRN); COM0 and console are not
- [ ] A file that already has such a name can still be opened, renamed to a good one and deleted
