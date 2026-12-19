---
id: T225
title: Notifications and controls on black beside a cropped desktop
status: in-progress
owner: overlays agent
area: kit
created: 2026-12-19
updated: 2026-12-19T00:50Z
parent: T203
---

## Goal

The owner, 2026-12-18, after seeing the notification candidates (T203): "For the notification center, let's try something else. If we look at the desktop option where the space UNDER the menu bar is rounded, with the menu bar itself black, we can try something in the same direction: The control center + notification center would be to the right, and would open by having the rounded area be cropped to the left. It wouldn't move the windows, it would crop instead. And the notification center/control center would be on the back space to the right."

The coordinator's reading: on the rounded-desktop variant with the black menu bar (T133), the desktop is a rounded area under the bar. Opening the panel makes that area narrower from the right (its right edge, with its rounded corners, moves left); everything inside stays where it is and is clipped; the black that appears at the right, continuous with the black bar, holds the quick controls (T193's) and the notifications (T203's). "back space" is read as "black space".

## Done when

- [x] A live entry in the canvas under Prototypes / Desktop, on the desktop with the black menu bar and the rounded area under it: the control center and the notification center sit on black to the right, shown by cropping the rounded area from its right edge; windows, wallpaper and dock do not move, they are cropped
- [ ] Opened and closed from the bar's end and by a key; the keyboard, the roles and the names held by a behaviour check; case entries (closed, open with few and many notices, light and dark, a window under the crop)
- [ ] The choices that are the owner's named with options (motion or none, the panel's width, what a banner does in this design, the dock); the candidates already shown unchanged
- [ ] Looked at by the coordinator on main and put to the owner

## Log

- 2026-12-19T00:16Z started
- 2026-12-19T00:22Z Built the crop (an additive prop of the desktop), the column on black (a design of the center), the live entry and seven case entries, a test app and a behaviour check; first quick checks on the remote machine next.
- 2026-12-19T00:31Z The earlier entries' pictures (116, light and dark, every Desktop entry) are identical before and after, compared pixel by pixel on the remote machine. The behaviour check passed its keyboard, roles, clearing and not-moved parts; the press tests measured the wrong edge and are fixed. The remote machine is busy, so the workflow is started on the branch.
- 2026-12-19T00:32Z Workflow run started on kit/t225 (run 50418777838); a section 11 for this direction is in kit/design/notifications.md.
- 2026-12-19T00:35Z Remote quick run: the behaviour check passes all ten parts (opens focused, roles and names, clock expanded, Escape back to the clock, clear one, not moved, no press under the black, a press where the window shows, clear all, a press on the background closes). Pictures of the eight entries read in light and dark. The narrow entry now shows Files alone (the picture checks stopped on Messages reaching past a 1280 screen).
- 2026-12-19T00:35Z checked: A live entry in the canvas under Prototypes / Desktop, on the desktop with the black menu bar and the rounded area under it: the control center and the notification center sit on black to the right, shown by cropping the rounded area from its right edge; windows, wallpaper and dock do not move, they are cropped
- 2026-12-19T00:50Z Run on the previous commit: the picture checks measured Messages' close button covered by Files (the checks cannot see a window over another); Messages now in front, as on the other desktop entries, and still the window cut by the crop. New run started by the push.
