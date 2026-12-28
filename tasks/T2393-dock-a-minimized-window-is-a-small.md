---
id: T2393
title: Dock: a minimized window is a small picture of itself
status: in-progress
owner: t2390-dock-windows
area: kit
created: 2026-12-28
updated: 2026-12-28T19:58Z
parent: T780
---

## Goal

A minimized window first shows in the dock as its app's icon with its title (T2390).

Next it is shown as a small picture of what it last showed, as on a Mac. The compositor draws it at the place that the dock names. So the dock's program never gets to see what is in a window.

The way from the window to its place in the dock (T1941) needs the same.

## Done when

- [ ] A minimized window stands in the dock as a small picture of itself, drawn by the compositor, and its content never goes to the dock's program

## Log

- 2026-12-28T19:54Z started
- 2026-12-28T19:58Z The plan is agreed with the coordinator. Nothing is built yet.
  - The compositor makes a small picture of a window as it is minimized, from the one that its fade has already. It keeps it until the window is back or closed.
  - The dock says where each belongs, with each frame of its own. The compositor draws the picture there, under the dock's own pixels. The dock's program never gets to see it.
  - At most 144 pixels a side and 64 windows: 5.3 MB in all. The renderer does not have to change.
  - Where there is no picture, the app's icon stands there as today.
  - Branch kit/t2393-window-pictures, from the joint tree of the 66th.
