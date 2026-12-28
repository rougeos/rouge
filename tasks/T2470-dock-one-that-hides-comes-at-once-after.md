---
id: T2470
title: Dock: one that hides comes at once after the screen's scale changed
status: queued
owner: t061-frost
area: kit
created: 2026-12-28
updated: 2026-12-28T20:44Z
parent: T780
---

## Goal

When the scale of the screen changes while the dock is away, it can take up to 2 seconds until the dock comes at the edge. Measured in a check: 2.05 s once and 0.5 s once.

The likely reason: its program draws once a second while it is away, and needs two or three frames until the part that takes the pointer lies where the new scale has it. That is not proved.

It is rare, since a scale is changed in Settings. A way that seems right: normal frames for a moment after a new size or scale.

## Done when

- [ ] The cause is read from the frame counts, not guessed
- [ ] After a change of the screen's scale or size while the dock is away, it comes at the edge as fast as at any other time
- [ ] At rest and away, its program draws no more often than today
