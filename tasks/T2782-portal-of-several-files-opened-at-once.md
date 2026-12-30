---
id: T2782
title: Portal: of several files opened at once, each keeps its own right to be saved
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T11:25Z
parent: T659
---

## Goal

When a person opens several files at once in another app and one of them is read-only, today all of them are given for reading only. The owner, 2026-12-30, on T659: "if one file is readonly, you open all of them as readonly? ... I would just maybe show it in the list ... and the app can display an error when it tries to save."

The portal gives each file to the app by itself already. Only the mark that says whether it may be saved is one for the whole choice. And a file that is marked so and cannot be written is refused and falls out of the choice. So the base's half is small: a file that cannot be given for saving is given for reading.

## Done when

- [ ] An app that is given several files at once may save the ones that the person can write, and may only read the others; no chosen file is left out
- [ ] Reading only, where the person or the app asked for it, still holds for every file
- [ ] A test with a sandboxed app and a mixed choice shows both, and is red without the change
- [ ] The desktop's service answers 'may save' for a mixed choice only on an image that has this

## Log

- 2026-12-30T11:20Z Order: the base's half goes first or in the same image as the desktop's half (T935). The other way round, a read-only file would be missing from what the app gets. It is taken up after what the laptop needs.
- 2026-12-30T11:23Z The owner has ended the design round of the Open dialog, 2026-12-30: "Ship it." So this is built now, on a branch of its own; the desktop's half follows it.
- 2026-12-30T11:25Z started
