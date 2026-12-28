---
id: T2464
title: Compositor: a window goes to its place in the dock on a curve, and comes back
status: queued
owner: t2390-dock-windows
area: kit
created: 2026-12-28
updated: 2026-12-28T20:22Z
parent: T1941
---

## Goal

A minimized window travels to its place in the dock on the curved path that the owner chose, and comes back the same way. Today it fades where it stands.

The owner, 2026-12-28: "Let's go with curved for now. But also: this whole preview is REALLY slow, not sure if it's the blur or something else, but we're going to need all this to be WAY faster on the real OS."

The design, its preview and its thread stay in T1941. This task builds in the compositor what the preview's code has now, with its numbers in one table, so that a change of the design is a change of numbers.

It comes after the small pictures in the dock (T2393): the window arrives where its picture is, and the compositor knows that place from there.

## Done when

- [ ] A window goes to its place in the dock on the curve and comes back from it, and one called back on its way turns round from where it is
- [ ] The numbers of the movement are in one table in the compositor, the same as in the preview
- [ ] The time of a pass while a window moves is a bound in the check, for a small window, a large one and three at once
- [ ] With reduced motion it is a fade in place, and so where the dock names no place for it
