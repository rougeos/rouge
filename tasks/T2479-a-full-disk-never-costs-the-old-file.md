---
id: T2479
title: A full disk never costs the old file: room kept back in a person's folder, and a warning before it is full
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T21:08Z
parent: T178
---

## Goal

Tried on our image on 2026-12-28: with the disk full to its end, one of the usual ways in which programs save leaves an empty file. The program is told that saving failed, and the old text is gone.

It comes from GLib, a library that many Linux programs use. Its newest source has the repair; no release has it yet. Programs that save by another of its calls keep the old file. Which apps are touched is not known. None of our own programs uses that call.

An app from a store brings its own copy of the library, so a repair in our image alone would not reach it.

- **Ours to do:** the disk should not become full to its end. Some room is kept back that a person's programs cannot use up, and the person is told before it gets that far.
- **External disks:** on a stick with the NTFS format and no room left at all, 3 to 14 of 200 saves lost the old file. With 4 KB of room none did. FAT and exFAT lost none.

Nothing that is in use today is known to have lost a file.

## Done when

- [ ] A person is told in time that their disk is nearly full, in our own words, with the way to Settings' page on disk space
- [ ] In a person's folder on our image a save either goes through or leaves the old file as it was, also with the ways of saving that lost it before; seen red without the change
- [ ] The same question is answered for external disks: what Files does before it replaces a file on a volume with no room left
- [ ] GLib's release with the repair is in our base and in the runtime that apps use, or a note says when it is expected
