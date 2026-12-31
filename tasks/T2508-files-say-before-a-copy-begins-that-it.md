---
id: T2508
title: Files — Say before a copy begins that it cannot fit
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-30T23:19Z
---

## Goal

Today a copy begins without a look at the free room, runs until the disk refuses it, and only then says that there is not enough space.

While it runs into the end, everything else that saves in that moment is refused too. With one usual way of saving, a file that is refused loses its old text (T2479, measured on our image).

A copy of one large file or folder is the most likely way to fill a disk. If Files does not begin what cannot fit, that case is gone, and the person hears it at once.

- **Within the person's folder, do not ask the file system.** The folder grows while it is written to, so its own free room is too small a number. `storage.report` has the right one: the copy cannot fit when it is larger than `free` plus `shared`, both `whole`.
- **On an external disk** the file system's own free room is the number.
- **A copy that shares its blocks** with the original, on the same disk, needs no room.
- It stays a help and no promise: other programs write too, so the refusal in the middle stays handled as it is.

Asked for by the OS side. It blocks nothing.

## Done when

- [ ] A copy that is known not to fit is refused before a byte is written, in the words Files has for a full disk; seen writing without the change
- [ ] A copy that would fit once the person's folder has grown still begins
- [ ] With no reading, or a figure that is not whole, the copy begins as today

## Log

- 2026-12-30T23:19Z Placed with Files transfer follow-up after the current conflict and recovery work. Check how a growing Home and copies that share disk blocks affect the estimate before using it to refuse a copy.
