---
id: T2954
title: Menus: a check of an item chosen as another window comes in front fails now and then
status: done
owner: t2954-menu-chosen
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T741
---

## Goal

A check of the menu bar's menus fails about once in many runs, on both days it was run (three times seen, 30 and 31 December, always with the OpenGL painter on arm64).

The person chooses an item and then clicks another window before the app has answered. The item is refused, which is right. But the window that was clicked is not yet the one in front when the check looks.

Either the check looks too early, or the click on the other window got lost. The second would be a fault that a person can meet.

The check is in `desktop/compositor/test/steps/app_menu_chosen.py`, "the keyboard gone to another window meanwhile".

## Done when

- [x] The cause is known, and it is said whether a person could meet it.
- [x] The check passes twenty times in a row on both processors.

## Log

- 2026-12-31T12:38Z assigned: t2954-menu-chosen
- 2026-12-31T12:38Z Taken up now: the check makes every whole run harder to read, and a lost click would be a fault that a person can meet. Works from build 86.
- 2026-12-31T12:38Z started
- 2026-12-31T12:40Z Read the code: the refusal is written to the bar at once, the line naming the window in front only afterwards. Trial started (hosted run 52966274413): the step alone, traced, with and without a delay before that line, and under load.
- 2026-12-31T13:57Z Cause: the check read the window in front too early. A click is not lost, so a person cannot meet it. The bar is told 'refused' as the keyboard leaves, and which window is in front a moment later (under 1 ms in the traces).
  - Proof (hosted run 52966274413): old check, 106 of 240 red under load; 20 of 20 red on each painter with that line held 100 ms; 0 of 20 without.
  - Repair baa67606bf on kit/t2954-menu-chosen: the check waits up to 3 s for the window. Run 52971470526: with the 100 ms hold 0 of 20 red on each painter, under load 0 of 240; with the click broken on purpose (two ways) 5 of 5 red.
  - The step alone, 20 in a row, both painters, all green: arm64 run 52971480436, x86_64 run 52971504659. No desktop workflow run on this head yet.
- 2026-12-31T13:57Z checked: The cause is known, and it is said whether a person could meet it.
- 2026-12-31T13:57Z checked: The check passes twenty times in a row on both processors.
- 2026-12-31T13:57Z Joined into build 86. Its whole desktop run is the last proof; the task is closed when 86 is on main.
- 2026-12-31T15:37Z No agent is at work on it: the repair is in build 86 (9716be8b25), whose last whole runs are going. Closed when 86 is on main.
- 2026-12-31T16:42Z done

## Result

The check of a chosen menu item waits for the window in front, so it no longer fails now and then.
On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
