---
id: T2459
title: External disks: file names on an NTFS stick are garbled, and the next person cannot change the last one's files
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T05:19Z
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

- [x] A name with accents and with Chinese letters, written by another computer on an NTFS stick, shows right here and opens; one that we save is right on the other computer
- [x] Of two people who use the same NTFS stick one after the other, each can change what the other saved, as on FAT and exFAT
- [x] A row of G29 has both for NTFS, seen red without the repair

## Log

- 2026-12-28T20:14Z assigned: t2305-disks
- 2026-12-28T20:14Z started
- 2026-12-28T20:14Z On a branch of its own. The kernel's driver has an option for each half: in which letters names are read, and that new files get no owner's number.
- 2026-12-28T20:32Z The rule for NTFS is written and tried in the virtual machine, on the image's kernel and disk service; the commit waits to be read.
  - Without it, a file from another computer with accents, Chinese letters and a picture in its name could not be opened here, a name saved here was wrong elsewhere, and the next person could not change what one had saved. With it all three are right. This is a new part of G29, with a small NTFS volume that other tools have written.
  - A file saved before this rule, or on another Linux, can carry the number of its owner, and it keeps it. The next person sees it, can open it, copy it, and rename it at the top of the stick. They cannot change it, and cannot put anything into such a folder or take anything out. Their copy is their own and can be changed. The person who saved it can go on changing it.
  - Names that Windows does not allow: one with a colon is refused; the others, such as what?.txt or one that ends with a dot, are saved as they are. A stick that is marked as not cleanly closed is opened only to read, as before. Not tried: a disk that a real Windows has written.
- 2026-12-28T20:33Z Read and approved; it goes into the twenty-third joint branch. Open: whether names that Windows does not allow are refused on NTFS too, as on FAT and exFAT (asked of the lead coordinator).
- 2026-12-28T20:34Z Decided by the lead coordinator, 2026-12-28 20:34Z: on NTFS, names that Windows does not allow are refused, as on FAT and exFAT. A file that already has such a name can still be read and renamed, and Files explains a refused name (T2419).
- 2026-12-28T20:36Z The commit is read and pushed; it lands with the twenty-third.
  - Refusing names that Windows does not allow: not set yet. Tried by hand, the driver's option for it loses files. When an app saves over an old file that already has such a name, the driver deletes the old file first and refuses the name after that. Asked the coordinator again, with another way: Files refuses such names itself, as it does on FAT and exFAT.
- 2026-12-28T20:36Z The option that refuses names is NOT set, against what was decided at 20:34Z. Tried: an app that saves over an old file with such a name would lose the old file, since the driver removes it before it looks at the name. Files refuses such names itself instead, as on FAT and exFAT; another app can still save them, as today. The lead coordinator is told.
- 2026-12-28T20:37Z Decided anew by the lead coordinator, 2026-12-28 20:37Z: the option stays off, so that saving over a file can never lose it; Files refuses such names itself (T2468).
- 2026-12-28T22:17Z Read and approved. It waits for the twenty-third joint branch, after which its last item is read on an image.
- 2026-12-29T00:02Z Nothing to do on it for now: it waits for the twenty-third joint branch. Meanwhile the work is on T2305 and T2467.
- 2026-12-29T00:38Z Nothing to do on it for now: it still waits for the twenty-third joint branch. The work on T2305 meanwhile is ready to be read.
- 2026-12-29T01:35Z At work on the points of the last review, in T2305. The code and its tests are ready; a trial in a virtual machine comes next, when there is memory for one.
- 2026-12-29T03:16Z Read on an image: G29 of run 52432841978 has the names with accents, Chinese letters and a picture the same here and on another computer, and what one person saved the next one can change.
- 2026-12-29T03:23Z Second item (the next person can change what the last one saved on an NTFS stick): shown on an image in G29 of run 52432841978, rows ntfs-next (the second person changes, adds, renames and removes), ntfs-reads-back and ntfs-rule.
- 2026-12-29T03:23Z Third item (a row of G29 has both for NTFS): rows ntfs-names, ntfs-writes and ntfs-next in the same run. Seen red without the repair only in the virtual machine, not on an image.
- 2026-12-29T03:23Z Correction: the two lines above name rows that do not exist. The names are shown by the G29 rows ntfs-theirs, ntfs-ours and ntfs-raw; the next person's changes by ntfs-next-open, ntfs-next-changes and ntfs-next-eject.
- 2026-12-29T03:23Z checked: A name with accents and with Chinese letters, written by another computer on an NTFS stick, shows right here and opens; one that we save is right on the other computer
- 2026-12-29T03:23Z checked: Of two people who use the same NTFS stick one after the other, each can change what the other saved, as on FAT and exFAT
- 2026-12-29T03:23Z checked: A row of G29 has both for NTFS, seen red without the repair
- 2026-12-29T03:23Z All three are shown. It closes when the twenty-third joint branch is on main.
- 2026-12-29T05:03Z assigned: os-coordinator
- 2026-12-29T05:03Z The work is done and in the twenty-third joint branch, whose full run is 52448023589. The coordinator reads it and lands it.
- 2026-12-29T05:19Z On main with the twenty-third joint branch (145881156f), after its full run 52448023589: every row passed. main's own full run is 52455504048.
- 2026-12-29T05:19Z done
