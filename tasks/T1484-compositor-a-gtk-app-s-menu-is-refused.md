---
id: T1484
title: Compositor: a GTK app's menu is refused its hold, and a scaled GTK window ends one pixel short at its right edge
status: in-progress
owner: t1484-gtk-menu
area: kit
created: 2026-12-24
updated: 2026-12-24T18:38Z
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
- 2026-12-24T18:33Z Cause of the refused hold, seen in real GTK 4.22.5 (gh-51643540204), at full size and three quarters alike:
  - GTK names the serial of the latest key press or release, or button press. We keep presses only.
  - F10 pressed and let go: grab(7), 7 is the release; refused twice, no menu. F10 held: granted with the press.
  - A key or Shift let go while the menu button is held down: refused the same way.
  - Plain, held, first clicks and after typing: granted.
  - The repair is with the coordinator before it is built.
- 2026-12-24T18:35Z The release of a key counts, as the coordinator allowed (#9976, #9977), at 0906143c3; new check step key_release with a fault for each rule. Running: gh-51645066845 (the step, unit tests, clippy, faults) and gh-51644750597 (Calculator's menu and the right edge's pixels).
- 2026-12-24T18:38Z The strip at the right edge is GTK's own drawing, not ours (gh-51644750597, Calculator 50 / GTK 4.22.5):
  - Our three quarters and GTK alone on a screen of the same smaller scale give the same buffer and the same last columns, at 1, 1.25, 1.5 and 2, both renderers. At 1 with OpenGL the keys' panel ends at 191 against 250 in both.
  - GTK draws the same partial column by itself, unscaled, at 1.25 and 1.5 (128 to 159 against 250 to 255 with OpenGL).
  - Its shadow margin of 25 points is not a whole number of pixels at such scales. Nothing is changed.
  - Calculator: a plain click and a click after typing hold the menu; a key let go while the button is down, or F10, is refused twice and leaves no menu. A plain click was not refused in any trial, so what was sent on the real machine is not known.
