---
id: T225
title: Notifications and controls on black beside a cropped desktop
status: in-progress
owner: overlays agent
area: kit
created: 2026-12-19
updated: 2026-12-19T00:22Z
parent: T203
---

## Goal

The owner, 2026-12-18, after seeing the notification candidates (T203): "For the notification center, let's try something else. If we look at the desktop option where the space UNDER the menu bar is rounded, with the menu bar itself black, we can try something in the same direction: The control center + notification center would be to the right, and would open by having the rounded area be cropped to the left. It wouldn't move the windows, it would crop instead. And the notification center/control center would be on the back space to the right."

The coordinator's reading: on the rounded-desktop variant with the black menu bar (T133), the desktop is a rounded area under the bar. Opening the panel makes that area narrower from the right (its right edge, with its rounded corners, moves left); everything inside stays where it is and is clipped; the black that appears at the right, continuous with the black bar, holds the quick controls (T193's) and the notifications (T203's). "back space" is read as "black space".

## Done when

- [ ] A live entry in the canvas under Prototypes / Desktop, on the desktop with the black menu bar and the rounded area under it: the control center and the notification center sit on black to the right, shown by cropping the rounded area from its right edge; windows, wallpaper and dock do not move, they are cropped
- [ ] Opened and closed from the bar's end and by a key; the keyboard, the roles and the names held by a behaviour check; case entries (closed, open with few and many notices, light and dark, a window under the crop)
- [ ] The choices that are the owner's named with options (motion or none, the panel's width, what a banner does in this design, the dock); the candidates already shown unchanged
- [ ] Looked at by the coordinator on main and put to the owner

## Log

- 2026-12-19T00:16Z started
- 2026-12-19T00:22Z Built the crop (an additive prop of the desktop), the column on black (a design of the center), the live entry and seven case entries, a test app and a behaviour check; first quick checks on the remote machine next.
