---
id: T441
title: Compositor: typing goes nowhere after an app closes with a menu open
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-22
updated: 2026-12-22T06:24Z
---

## Goal

When an app goes away while one of its menus is open, the keyboard is left on no window, although another window is on screen. What the person types goes nowhere until they click.

Found on 2026-12-22 while the focus feed (T431) was checked, and reproduced with two windows, B on screen throughout:
- A opens a menu, A's window is unmapped while the menu is open, the menu ends, A closes: the keyboard is on no window.
- A's program ends with its menu open (it quits from a shortcut, or crashes): the keyboard is on no window, and stays so after a key press.

Closing a window with no menu open is right today: the keyboard goes to B.

Cause, from the code: when a window goes, the keyboard is moved only if it was on that window's own surface, not on one of its menus; a window that is unmapped when it goes is never looked at; and the end of a menu's grab gives the keyboard back to the menu's window without asking whether it is still on screen.

## Done when

- [ ] Both cases above end with the keyboard on B; each has a check that was seen to fail first, on both renderers.
- [ ] A window that goes while unmapped, and the end of a menu whose window is gone or unmapped, give the keyboard to the top window.
- [ ] The desktop workflow is green on the exact head, its lines read.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T06:16Z started
- 2026-12-22T06:24Z Started on kit/T441-focus-after-menu, from main at 95adad44 (T431 landed).
  - New step focus_after_menu: B is on screen, A has a menu open, and each case ends with a key that must reach B. On main's compositor it fails 6 checks on each renderer:
  - A unmapped with its menu open, then the menu ended: the keyboard was on the unmapped A;
  - then A closed: on no window;
  - A's app went with its menu open: on no window;
  - an exclusive layer surface opened over A's open menu, then A went or unmapped: the layer never had the keyboard (the menu's grab kept it), and afterwards it was on no window.
  - The submenu cases (a popup of the popup) already passed on main; they are kept as guards.
  - The probe gains submenu.
