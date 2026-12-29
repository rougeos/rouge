---
id: T2464
title: Compositor: a window goes to its place in the dock on a curve, and comes back
status: queued
owner: t2390-dock-windows
area: kit
created: 2026-12-28
updated: 2026-12-28T23:35Z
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

## Log

- 2026-12-28T21:07Z The plan went to the coordinator. In short: the fade's finished picture moves, on springs with the preview's numbers; it starts at once toward the bar's end and turns to the place that the dock names; it is in front of the dock and under the menus. With reduced motion, with no picture in the dock, or from another screen it is a fade in place.
  - Nothing is built before the coordinator's yes and before T2393 is handed in.
- 2026-12-28T21:09Z The coordinator's yes to the plan, with the cases settled:
  - With no place named in time, the window fades where it then is, after a short bound.
  - On its way it takes no press. A press in the dock or Command-Tab turns it round, and one that closes itself fades where it is.
  - The lock, a sleep, another person's session, and a change of the screens or the scale end every movement at once.
  - An app is told what it is told today, at the same moment.
  - The time of a pass at 4K and scale 2, away and back, beside the fade's, comes first in the hand-in.
  - It follows T2393, for the 68th build.
- 2026-12-28T22:08Z Written in its first state on kit/t2464-dock-way, with the pictures' branch (T2393) in it, a check that holds the path against the preview's own numbers, and the README. Not built yet: both hosted places are taken by T2393, which comes first.
- 2026-12-28T23:35Z On the 68th's tree: branch kit/t2464-way.
  - Of 14 faults put back 12 were seen red (gh-52403383849). One did not compile and one was missed: a window that loses its place when it is turned round. The check now compares a turned window with the numbers of the path.
  - Running: gh-52409573290, aarch64, with ten faults.
- 2026-12-28T23:35Z What the owner will see, and judges.
  - Press a window's yellow button. The window shrinks into its own small picture in the dock: it leaves its place at once, bends a little on its way, and lands where the picture then is. The other small pictures make room as they do today.
  - Press that picture. The window comes back by the same path, at its full size.
  - Press while it is still on its way, and it turns round where it is, without a jump.
  - To judge: is it fast enough, is the bend right, and does it look like one window all the way. The numbers are the preview's, in one table, so a change of speed is a change of a number.
  - It fades in place, as today, in four cases: with reduced motion, from another screen than the dock's, with no dock, and when the dock does not name a place in a quarter of a second.
