---
id: T2393
title: Dock: a minimized window is a small picture of itself
status: queued
owner: t2390-dock-windows
area: kit
created: 2026-12-28
updated: 2026-12-28T13:57Z
parent: T780
---

## Goal

A minimized window first shows in the dock as its app's icon with its title (T2390).

Next it is shown as a small picture of what it last showed, as on a Mac. The compositor draws it at the place that the dock names. So the dock's program never gets to see what is in a window.

The way from the window to its place in the dock (T1941) needs the same.

## Done when

- [ ] A minimized window stands in the dock as a small picture of itself, drawn by the compositor, and its content never goes to the dock's program
