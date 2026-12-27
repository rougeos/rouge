---
id: T653
title: macOS: a font registered from bytes takes twice its size in memory
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

Measured in the emoji round (T131), 2026-12-23: a font registered from bytes on macOS takes about 2.2 times its file's size in memory.

It matters for an app of ours that ships a font of its own on macOS. On our desktop the fonts are the system's and are mapped from the image.

## Done when

- [x] The second copy is named, with a measurement A font registered from bytes on macOS costs about its own size once, or the reason it cannot is written down

## Log

- 2026-12-23T19:49Z assigned: t642-table-pictures
- 2026-12-23T19:50Z started
- 2026-12-23T19:52Z By reading, at today's pin: the second copy is ours, not the renderer's.
  - Our backend reads the file into a Vec and the renderer takes an Arc: turning one into the other makes a second buffer of the file's size and frees the first. macOS keeps a freed large buffer in the allocator's cache, where it still counts as the app's.
  - The renderer itself keeps the bytes once, and hands them to Core Text without a copy.
  - The repair is a few lines in our backend: the file is read into the one allocation the renderer keeps (branch kit/t653-font-bytes).
  - A macOS job measures three ways in one build: as today, one allocation, and the file mapped (branch kit/t653-mac-trial, never to land).
- 2026-12-23T20:00Z Measured. The macOS trial (run 51423898178, macOS 15.8.3, four starts a figure) does not show the fault: a font of 23 MB costs 23 MB whether it is copied or not.
  - The fault is macOS 27's: there a large buffer that is freed goes on counting as the process's. A small script of the allocator alone, on macOS 27.2.1, stands at 116 MB for a file of 58 MB read and copied, and at 58 MB read once; the same after 4 seconds and after other large buffers came and went.
  - So T131's 2.2 times was the freed copy, on a Mac with macOS 27.
  - Repaired: the file is read once into the buffer the renderer keeps (kit/t653-font-bytes, head 4c47f9f5f); a Linux build and two parts are running.
  - Open: the repaired app itself on macOS 27. A hosted runner with it exists.
  - A third way was measured too: the file mapped costs nothing in the footprint (0.0 MB for 23 and 28 MB).
- 2026-12-23T20:01Z The coordinator, 2026-12-23: the trial once more on macOS 27, and the read stays, no mapping, since a file overwritten under a running app must not end it. The macOS 27 run is started.
- 2026-12-23T20:09Z Shown in a running app on macOS 27.0.1 (run 51425695730, four starts a figure, footprint four seconds after the first frame):
  - a font of 23.3 MB costs 46.5 MB as main reads it, 23.6 MB repaired
  - a font of 55.3 MB costs 110.4 MB as main reads it, 55.5 MB repaired
  - So 2.0 times its size before, 1.0 after. On macOS 15.8.3 it is 1.0 both ways.
  - The Linux build passes, with the parts caret and inline-text at 155 passes, 0 failures (job gh-51425501068).
  - Ready for the coordinator: kit/t653-font-bytes, head 4c47f9f5f. No check guards it: main's macOS job runs on macOS 15, where the fault cannot show.
- 2026-12-23T20:09Z checked: The second copy is named, with a measurement A font registered from bytes on macOS costs about its own size once, or the reason it cannot is written down
- 2026-12-23T21:45Z blocked: Finished and reported; the branch is in the joint tree (kit/joint-e0, 0658efee2). Waits for that tree to land on main, which is the coordinator's.
- 2026-12-23T22:21Z The fault has a check now (T1080, by the agent of the hosted jobs): on macOS 27.0.1 a font of 23.3 MB counts 1.00 times its size with the repair and 2.00 times without it (run 51451543452). It lands after the repair. Until now nothing guarded it.
- 2026-12-23T22:44Z done

## Result

On main in 0b9084fa3: a shipped font is in memory once, 46.5 to 23.6 MB on macOS 27. A check on macOS 27 is written and comes with T1080.
