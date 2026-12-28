---
id: T2459
title: External disks: file names on an NTFS stick are garbled, and the next person cannot change the last one's files
status: in-progress
owner: t2305-disks
area: os
created: 2026-12-28
updated: 2026-12-28T20:14Z
parent: T2305
---

## Goal

Found in T2305's trial with real mounts, on 2026-12-28. Both faults are on `main` today.

- **Names.** "Grüße Zürich 你好.txt" from another computer shows as "Gr??e Z?rich __ __.txt" and cannot be opened. A name with such letters that we save is garbled on other computers.
- **The next person.** Our NTFS driver writes an owner's number on every new file and reads it back later, so what one person saved is read-only for the next one at this computer.

The cause: `mount_options.conf` has lines for FAT and exFAT and none for NTFS, so the driver's own defaults hold.

The repair in mind is one line for NTFS there: names in UTF-8, no owner numbers, and the masks of FAT. A first try was refused by udisks, which also has a list of the options it allows.

A name that was already saved garbled stays as it is: the stick has the wrong letters.

## Done when

- [ ] A name with accents and with Chinese letters, written by another computer on an NTFS stick, shows right here and opens; one that we save is right on the other computer
- [ ] Of two people who use the same NTFS stick one after the other, each can change what the other saved, as on FAT and exFAT
- [ ] A row of G29 has both for NTFS, seen red without the repair

## Log

- 2026-12-28T20:14Z assigned: t2305-disks
- 2026-12-28T20:14Z started
- 2026-12-28T20:14Z On a branch of its own. The kernel's driver has an option for each half: in which letters names are read, and that new files get no owner's number.
