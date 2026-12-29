---
id: T2468
title: Files: on NTFS too, a name that Windows does not allow is refused with its reason
status: done
owner: t2424-accounts-reset
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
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

- [x] In a folder on an NTFS volume, a new file, a new folder and a rename to a name that Windows does not allow end as an invalid name, as on FAT and exFAT
- [x] The names of old devices are among them on NTFS (CON, con.txt, COM1 to COM9, LPT1 to LPT9, NUL, AUX, PRN); COM0 and console are not
- [x] A file that already has such a name can still be opened, renamed to a good one and deleted

## Log

- 2026-12-28T21:08Z Also here, from the base's measurement: on an external NTFS disk with no room left at all, a rename over an existing file can lose the old one; with a few KB of room it does not. So the library looks at the room before it replaces a file on such a disk, and refuses with "no room".
- 2026-12-28T21:11Z Two more for Files (T2031), from the apps' coordinator:
  - Saving over a file that is there (Save As on a full NTFS disk) is looked at in the same way, on the folder that is held, before the app is let write.
  - The two answers are told apart: no room, and a name that Windows does not allow. Where the room is not known, it is said as unknown and not as safe. After a refusal no access is given.
- 2026-12-28T21:11Z assigned: t2424-accounts-reset
- 2026-12-28T21:12Z started
- 2026-12-28T21:12Z Started on kit/T2468-ntfs from kit/joint-66. The names told to apps-coordinator: pinChoice gets noRoom, roomUnknown and nameRefused.
- 2026-12-28T21:16Z 87ada5d402 on kit/T2468-ntfs: the name rule on NTFS (with the old devices), the room check for a save over a file in pinChoice, moves and the Trash keep old names usable. Hosted gh-52387240479 runs the tests and faults; then one kit run for the real volume (kit-coordinator agreed).
- 2026-12-28T21:22Z Hosted gh-52387240479 passed: 194 tests, clippy clean, 7 faults each red. Kit run 52388310126 dispatched for the real NTFS volume.
- 2026-12-28T21:38Z Kit run 52388310126: unit red on the interface list alone (pinChoice has three new answers); written anew, its check 10 of 10 here. Waiting for unit-rust before pushing.
- 2026-12-28T21:50Z kit/T2468-ntfs be6e5e483f pushed. Kit run 52388310126 on 87ada5d402: unit-rust green, and on a real NTFS volume there: PASS fs-volumes.ntfs.names-and-room.
  - Red: unit, on the interface list alone, written anew in be6e5e483f (its check 10 of 10 here); behaviour-8, FAIL lock.starts-restart, the lock screen's check, which this change does not touch.
- 2026-12-28T21:50Z checked: In a folder on an NTFS volume, a new file, a new folder and a rename to a name that Windows does not allow end as an invalid name, as on FAT and exFAT
- 2026-12-28T21:50Z checked: The names of old devices are among them on NTFS (CON, con.txt, COM1 to COM9, LPT1 to LPT9, NUL, AUX, PRN); COM0 and console are not
- 2026-12-28T21:50Z checked: A file that already has such a name can still be opened, renamed to a good one and deleted
- 2026-12-28T21:51Z On the tree of the 67th build (be6e5e483f), read by the coordinator. Files needs words for three new answers of a save: a name that is refused, no room, and room that is not known.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). On an NTFS disk too, a name that Windows does not allow is refused with its reason.
