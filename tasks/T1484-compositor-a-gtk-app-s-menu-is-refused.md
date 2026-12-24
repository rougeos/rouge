---
id: T1484
title: Compositor: a GTK app's menu is refused its hold, and a scaled GTK window ends one pixel short at its right edge
status: in-progress
owner: t1484-gtk-menu
area: kit
created: 2026-12-24
updated: 2026-12-24T18:20Z
parent: T761
---

## Goal

Seen on a real machine with Calculator (GTK 4) at three quarters of its size, as the GTK look was tried (T761).

- At a click on the menu button the desktop's log says twice that the menu's hold on the keyboard and the pointer is refused: the number the app names is not of an input event it was sent. The menu opens all the same and Escape closes it. Without the hold, a press outside the app may leave the menu open.
- The lower half of the window, the panel with the keys, ends one pixel short at the right edge: a thin darker line. It is not seen at full size.

## Done when

- [ ] The refused hold is made to happen in a check with a real GTK 4 app, at full size and at three quarters, and its cause is named with the events and serials that were sent
- [ ] A menu of a GTK 4 app holds the keyboard and the pointer as the menus of our own apps do: a press in another window or on the desktop closes it. What an app may not do today it still may not
- [ ] The strip of one pixel at the right edge of a scaled GTK window is explained, and gone if it is ours, at scales 1, 1.25, 1.5 and 2
- [ ] Checks on both processor types, each seen to fail with its fault put in

## Log

- 2026-12-24T18:18Z assigned: t1484-gtk-menu
- 2026-12-24T18:18Z started
- 2026-12-24T18:20Z A first trial is running on a hosted runner (gh-51642657921): real GTK 4 windows and Calculator, at full size and three quarters, with the wire's serials and the compositor's popup lines; pictures of the window's right edge at 1 to 2.
