---
id: T2037
title: Files' package: on a USB stick an item is known to be the same while the app holds it
status: in-progress
owner: t2037-held-items
area: kit
created: 2026-12-27
updated: 2026-12-27T11:48Z
parent: T2035
---

## Goal

The owner asked for external disks in Files (T2031). Most sticks have the file systems FAT and exFAT.

Files proves today that an item is still the same one by an identity that lasts (`identifyEntries`). These two file systems have none: they make an item's number up at each mount. So Files refuses there what it does in Home: rename, move, copy into a folder that was chosen.

While a program holds an item open, its number cannot go to another item. That is enough for one action, from the choice to its end. It does not last over a restart, and must never be told as if it did.

What is held keeps the volume busy: it cannot be ejected. So everything held on one volume must be let go together, at once, when an eject begins.

## Done when

- [ ] On FAT and exFAT, in the check's own mounted images, an app can prove that the item of a name is still the one it holds: after an edit in place and a rename yes; after it was deleted and made again, replaced by another, or the volume mounted again, no
- [ ] Each operation of @rouge-kit/fs has a line in the check for FAT and exFAT that says what it does there: rename, move, copy, a new folder, the Trash and back, opening, links; what it cannot do ends with a kind that Files can put into words
- [ ] What is held can be let go at once, for all items of one volume together, and the check shows that the volume can be unmounted then and not before
- [ ] The README says it, with an example; Apps knows how Files uses it

## Log

- 2026-12-27T11:44Z assigned: t2037-held-items
- 2026-12-27T11:44Z started
- 2026-12-27T11:46Z Read the package, the core and the volume check. Sent kit-coordinator the plan; waiting for the answer.
- 2026-12-27T11:48Z kit-coordinator accepted the plan with conditions (released is its own answer; refused names say the disk refused them; a measure for thousands of held items; case-only rename measured first). Writing the code.
