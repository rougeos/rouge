---
id: T2954
title: Menus: a check of an item chosen as another window comes in front fails now and then
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T12:22Z
parent: T741
---

## Goal

A check of the menu bar's menus fails about once in many runs, on both days it was run (three times seen, 30 and 31 December, always with the OpenGL painter on arm64).

The person chooses an item and then clicks another window before the app has answered. The item is refused, which is right. But the window that was clicked is not yet the one in front when the check looks.

Either the check looks too early, or the click on the other window got lost. The second would be a fault that a person can meet.

The check is in `desktop/compositor/test/steps/app_menu_chosen.py`, "the keyboard gone to another window meanwhile".

## Done when

- [ ] The cause is known, and it is said whether a person could meet it.
- [ ] The check passes twenty times in a row on both processors.
