---
id: T2219
title: Lock: what works while the screen is locked
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T22:47Z
parent: T1276
---

## Goal

Step 7 of the design page (section 8): what a person can do at a locked screen without the password. The volume and brightness keys with their pill, Play and Pause, a look at the battery, joining a network that the computer knows, and the power menu.

It needs the lock program first.

## Done when

- [ ] Each row of the page's table "While locked" has a line in the check: volume, brightness, media keys with their pill, battery, network, keyboard layout, sleep, restart, shut down
- [ ] Nothing of the session is shown: no notification, no title of the music, no name of an app
- [ ] Restart and Shut Down go by the leave service; Sign Out is not offered

## Log

- 2026-12-27T22:47Z First question for this task, from T2218: which key goes from the password's field to the bar without costing the password anything?
  - A menu that opens only by a pointer shuts out a person who has none. T2218 builds no menu in the program, so nothing is lost before this task.
