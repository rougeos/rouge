---
id: T627
title: A second click at another place, right after the first, is lost about once in 300
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T05:39Z
---

## Goal

Found beside T596, on main too: when two clicks at two different places reach an app in one burst (move A, click, move B, click, nothing between them), the second click is lost about once in 300 bursts. Never when the two are 50 ms apart, never the first click; at 2 and at 4 CPUs.

It is not the test tool's pipe: the whole burst is one write, read the same by the old tool and the fixed one.

Two suspects, neither proven. The app's side: the second motion and press reach the app while it still handles the first click, and the press is hit-tested at the old place (the area of T444). Or the tool: its two clicks carry the same millisecond and no frame between them, which a double-click rule could read as one.

It matters if it is ours: a person's quick second click somewhere else must never be dropped.

## Done when

- [ ] A lost try caught with the app's input trace: whether the second press reached the app, and where it was hit-tested
- [ ] The side named. If ours: fixed, with the burst as a check that passes 3,000 of 3,000. If the tool's: the tool sends what a real device would, and the check's text says so
