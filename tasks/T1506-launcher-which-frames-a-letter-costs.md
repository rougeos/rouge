---
id: T1506
title: Launcher: which frames a letter costs
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T21:15Z
parent: T972
---

## Goal

A letter typed in the launcher changes what is on the screen in as few frames as it can.

The newest reading of the launcher on a real machine looks as if a letter whose results change costs three frames, not two. That is worked out from the times; nobody has seen it.

A repair of the renderer that is about to land (T1492) takes away one frame that panels drew twice, so the measuring starts after it: one job on a hosted runner that names what each frame changes.

From the same reading, to be looked at with it: the panel answers its key a little later than in the image before. It is far below one refresh of the screen, and nobody would see it, but it is not known why.

## Done when

- [ ] Named by a run: which part of the panel each frame after a letter changes, with the renderer's pin of T1492
- [ ] A frame that is not needed is gone, or it is written down why it stays
- [ ] The same for the time from the key to the panel: whether the desktop's own changes made it longer between the two images
