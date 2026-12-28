---
id: T2305
title: External disks: safe to pull out without ejecting, and who still uses one
status: in-progress
owner: t2034-external-disks
area: os
created: 2026-12-28
updated: 2026-12-28T06:12Z
parent: T2034
---

## Goal

A person can see whether a USB drive may be pulled out, mostly without ejecting it, and is told by name what still uses it when it may not.

The owner, 2026-12-28, in T2036: "Removable drives are a pain for users to use in Windows/MacOS because it's not clear when they need to eject or not, and when they try to, their often told that "some mysterious program" is using the drive. We need to solve ALL of these:"

- "Have some indicator of whether the drive is in use or not, and whether it's safe to unplug (without ejecting potentially)."
- "When trying to eject, have a clear message indicating WHAT is using it, and maybe offering to kill that process and eject after."
- "Do some research to better understand user frustrations so that we can properly solve this age old problem."

Files draws it and Apps does the research (T2036). This task is what the system's disk service has to give for it (T2034). Today it says that a volume is busy and not by whom, and it calls a drive safe only after an eject.

First a design with a trial, at most one page: when a drive at rest can honestly be called safe, on each file system that we open, and what it costs in speed.

## Done when

- [ ] A drive that nothing is writing to is brought to a state on its own, within seconds, in which pulling it out loses nothing and leaves its file system clean; shown for FAT, exFAT, NTFS and a Linux file system by pulling a virtual stick at that moment
- [ ] The service says for each drive: safe to pull out, being written to, or in use, and by which app or program, with the name a person knows
- [ ] What it costs in speed is measured: many small files and one large one, with and without it
- [ ] An app that holds the drive can be asked to close, and the eject goes on after it; nothing is ended without the person's yes, and what an app has not saved is said first
- [ ] The interface is agreed with Apps and Kit before it is built; read by both outside readers before it merges

## Log

- 2026-12-28T06:09Z started
- 2026-12-28T06:09Z Begun with the design and its trial; nothing is built into the service yet
  - Read first: the library on who holds a thing (T113, parked on base/who) and the rule that a message names the app (D88)
  - Next: a virtual stick pulled out at rest, for FAT, exFAT, NTFS and a Linux file system
- 2026-12-28T06:12Z From Apps' research into what people report on other systems, taken as requirements for the design:
  - Previews, folder watchers and search give way first, and never reopen a drive behind a notice that it is safe.
  - Writing that is being finished, work that is open, and "not known" are told apart.
  - "Safe" is said of the whole drive, and withdrawn before a new use begins, other signed-in people included.
  - After an app has quit in the ordinary way the eject is tried again on the same drive only; a cancelled save stops it.
  - Names and the question to quit are in the desktop's own dialog, not in Files (D173).
