---
id: T441
title: Compositor: typing goes nowhere after an app closes with a menu open
status: done
owner: compositor agent
area: kit
created: 2026-12-22
updated: 2026-12-22T06:50Z
---

## Goal

When an app goes away while one of its menus is open, the keyboard is left on no window, although another window is on screen. What the person types goes nowhere until they click.

Found on 2026-12-22 while the focus feed (T431) was checked, and reproduced with two windows, B on screen throughout:
- A opens a menu, A's window is unmapped while the menu is open, the menu ends, A closes: the keyboard is on no window.
- A's program ends with its menu open (it quits from a shortcut, or crashes): the keyboard is on no window, and stays so after a key press.

Closing a window with no menu open is right today: the keyboard goes to B.

Cause, from the code: when a window goes, the keyboard is moved only if it was on that window's own surface, not on one of its menus; a window that is unmapped when it goes is never looked at; and the end of a menu's grab gives the keyboard back to the menu's window without asking whether it is still on screen.

## Done when

- [x] Both cases above end with the keyboard on B; each has a check that was seen to fail first, on both renderers.
- [x] A window that goes while unmapped, and the end of a menu whose window is gone or unmapped, give the keyboard to the top window.
- [x] The desktop workflow is green on the exact head, its lines read.
- [x] Checked by the coordinator and on main.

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
- 2026-12-22T06:33Z Pushed 3e8bc14c (the checks) and d934e23a (the fix); desktop run 50991216767.
  - The fix:
  - a window that goes, mapped or not, moves the keyboard on when it was on any surface of it or on a dead one, after its menu's grab ends;
  - the end of a menu's grab gives the keyboard to the menu's window only if it is on screen, else to an exclusive layer surface, the top window, or nothing;
  - an exclusive layer surface ends a menu's grab before taking the keyboard (the grab kept it from the layer).
  - Locally on both renderers: focus_after_menu green (8.4 s); run, protocol, popup_grabs, shell, modes, stuck, first_click, lesser, focus_feed, scale_follow and scale_follow_review green; 66 unit checks; clippy clean.
- 2026-12-22T06:33Z checked: Both cases above end with the keyboard on B; each has a check that was seen to fail first, on both renderers.
- 2026-12-22T06:33Z checked: A window that goes while unmapped, and the end of a menu whose window is gone or unmapped, give the keyboard to the top window.
- 2026-12-22T06:50Z Desktop run 50992663862 on 5f585099 is green in all four parts: 22 T441 checks pass and none fail; focus_after_menu takes 8.0 s (pixman) and 8.1 s (gles), now in the step table as (8, 8).
  - Head and lines sent to the coordinator.
- 2026-12-22T06:50Z checked: The desktop workflow is green on the exact head, its lines read.
- 2026-12-22T06:50Z checked: Checked by the coordinator and on main.
- 2026-12-22T06:50Z done

## Result

On main as 8a5c7ed5, from head 5f585099 on desktop run 50992663862, read by the coordinator: 22 lines of the new step pass on both renderers, none fail.

When an app goes away or its window is unmapped while one of its menus is open, the keyboard now goes to the next window. Before, it was left on no window and what a person typed went nowhere until they clicked. The cases were seen failing on main's compositor first.

One widening, accepted: an exclusive layer surface (a lock screen, a launcher) that opens while a menu holds the keyboard now ends that menu and takes the keyboard. Before, keys kept going to the menu under it.

Not tried on hardware: it reaches the laptop with the next image.
