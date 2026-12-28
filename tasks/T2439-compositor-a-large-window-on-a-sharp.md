---
id: T2439
title: Compositor: a large window on a sharp screen is minimized with motion too
status: queued
owner: t2390-dock-windows
area: kit
created: 2026-12-28
updated: 2026-12-28T17:10Z
parent: T2390
---

## Goal

On a screen at scale 2 a large window disappears into the dock at once, with no motion. A smaller window fades and shrinks as it should.

The picture that is moved may hold 4 million pixels at the most, and a window of 1200 by 800 points at scale 2 has 4.9 million.

A bound on the memory is right. A picture at half the size would keep within it, and nobody sees the difference while it shrinks.

Found on 2026-12-28 while T1941's way into the dock was measured.

## Done when

- [ ] On a screen at scale 2 a large window goes into the dock and comes back with the same motion as a small one, seen in a check that is red without the repair
- [ ] The memory that its picture takes stays within a bound, said in the README
