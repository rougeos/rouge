---
id: T1131
title: Icons: the owner's look at a real 1x screen
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T00:20Z
parent: T041
---

## Goal

The owner chose how icons are drawn on an ordinary display (T041), from pictures and a simulation: centered lines stay soft, everything else lands on whole pixels.

The owner, 2026-12-24: "let's schedule some testing on a real 1x screen at some point so that I can confirm that it's really the best approach. We can always switch to option 1 later if it turns out not to be amazing."

It needs an ordinary monitor, one whose display scale is 1. Two ways: a monitor plugged into the owner's Mac, with the canvas window on it; or the one on the test PC, when the owner is next to it.

It waits for T041's build, so that the real drawing is judged and not a simulation.

## Done when

- [ ] The page opens on a real display at scale 1, with a switch between the ways, and says in one line what to look at
- [ ] The owner has looked at 12, 14 and 16 px icons there and said which way stays
