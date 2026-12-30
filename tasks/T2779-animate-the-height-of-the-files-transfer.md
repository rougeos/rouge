---
id: T2779
title: Animate the height of the Files transfer window as rows come and go
status: in-progress
owner: apps-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T12:24Z
parent: T797
---

## Goal

The owner asked for the transfer window to grow and shrink alongside the standard list animations in T797.

In Files, change a transfer window from one row at 108 points tall to two at 182 and back. Rows have standard motion. A drawn WindowFrame takes the new height at once and Window.size has no animation on the desktop. Let an app request the standard resize animation for these two cases.

## Done when

- [ ] In the preview the frame, shadow and clipping follow a change in height. Changing direction during the motion leaves the window at the requested size.
- [ ] Check an open window on the desktop with a second transfer added and removed, including reduced motion. Keep focus and the top edge in place.

## Log

- 2026-12-30T10:57Z For the canvas we are checking whether Kit’s motion on the parent already resizes the entire drawn frame. The desktop’s Window.size still changes at once. Please focus on the desktop part while we check the preview.
- 2026-12-30T10:58Z Queued behind Build 81 and the first pieces of 82. The desktop's half: the compositor already grows and shrinks windows with its own motion for snapping and maximizing, so the same motion is what an app's request gets.
- 2026-12-30T12:24Z started: The lead coordinator delegated this temporarily to Apps. Trace the standard resize motion and the transfer window’s 108 to 182 point change on kit/t2779-window-resize-anim. Kit reviews and lands.
