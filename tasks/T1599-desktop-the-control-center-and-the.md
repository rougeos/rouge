---
id: T1599
title: Desktop: the Control Center and the notifications as a real piece of the shell
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T17:17Z
parent: T203
---

## Goal

The column that the clock opens, on the real desktop: the Control Center on top, the notifications under it, and the banners.

The owner approved the design on 2026-12-26 (T203): "Rest of design is good. Let's ship that for not. We'll iterate for details later." Until now it is a drawing in the canvas with made-up notices.

Why now:
- A notification of an app is shown nowhere on the real desktop.
- The owner asked for the sign that an app keeps the screen on as a tile in the Control Center (T868, 2026-12-26). The desktop has no other place to show it or to stop it.

First a page, before any code:
- What each tile reads and changes, which service of the base gives it, and what is missing there. A tile whose service is not there is left out, not drawn dead.
- Who receives notifications: the standard bus name for apps outside a sandbox, and the portal for apps inside one. Any program can send them, so what one app may send, how often and how large has a bound, and an app is named by the system and never by its own word.
- Where past notices are kept, and for how long. The apps' way holds here too: a table in SQLite that the column draws from.
- How the desktop is cropped beside the column at the screen's full rate, with real windows under it.
- The steps, each of which can land alone: the column with the tiles that work today, then the banners, then the kept notices.

The code that receives notifications goes to both outside readers before it lands.

## Done when

- [ ] The page: tiles and their services, who receives notifications and with which bounds, what is kept, the crop, the steps; what the base must give is with the OS coordinator
- [ ] The column opens from the clock on the real desktop, with the tiles that have a service, and the crop holds the screen's rate
- [ ] Keep Awake names the app that keeps the screen on and stops it (T868)
- [ ] Banners and kept notices for apps outside and inside a sandbox, read by both outside readers

## Log

- 2026-12-26T17:11Z The page is begun, by an agent of its own: tiles and services, who receives notifications and with which bounds, what is kept, the crop, the steps. No code before it is read.
- 2026-12-26T17:11Z started
- 2026-12-26T17:17Z The reading is done and the plan is with the coordinator by message: where each process and file stands, and three choices.
  - The choices: the portal alone at first or the standard bus name too; who writes the table of kept notices; a module of the portal service or a service of its own.
  - Found: nothing on main writes the appearance file that the portal service reads, so the Dark Mode, Increase Contrast and Reduce Motion tiles need that first.
  - The page is written when the choices are answered.
