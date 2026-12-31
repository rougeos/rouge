---
id: T1599
title: Desktop: the Control Center and the notifications as a real piece of the shell
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-27T13:32Z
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

## Choice

How long should the notifications column keep a notification that you did not clear?

The plan for the real notifications and the Control Center is written: kit/docs/proposals/notifications-and-controls.md. This is its one question for you.

- A cleared notification goes at once, whatever you choose.
- They stay on this computer only, in no backup.

1. A week, then it goes by itself
2. Until I clear it
3. Until I sign out

Lean: 1

## Answer

- 2026-12-27T13:27Z option 1: A week, then it goes by itself; Let's make sure that apps have ways to clear notifications. When I open a conversation in Slack, it should clear the notifications for that conversation since they're not relevant anymore. Also, we should keep an archive of dismissed notifications, like on Android, so they can still be found for a little longer (unless removed by the app of course).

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
- 2026-12-26T17:24Z The page is written and with the coordinator for reading: kit/docs/proposals/notifications-and-controls.md on kit/t1599-notifications-page, 29ec4b953. Text only, no check run.
  - Settled by the coordinator: the portal alone at first, the desktop's program writes the table, a service of its own receives.
  - Found: kept notices belong in the cache folder, since the rest of the settings folder goes into the history and the backups.
  - Found: the first-launch dialog has no task of its own (nearest: T277, Q141), and a product image waits for it before apps can send notices.
  - Found: the notice after a power cut waits for T1621, whose file is not on main.
  - One question for the owner is on the page, not asked yet: how long notices are kept.
- 2026-12-26T17:25Z asked: How long should the notifications column keep a notification that you did not clear? The plan for the real notifications and the Control Center is written: kit/docs/proposals/notifications-and-controls.md. This is its one question for you. - A cleared notification goes at once, whatever you choose. - They stay on this computer only, in no backup. (1: A week, then it goes by itself; 2: Until I clear it; 3: Until I sign out)
- 2026-12-26T17:25Z The page is read, accepted and on main (662bdd7d6). The owner is asked how long a notification is kept; nothing in the first two steps waits for that.
  - The first step is handed out now: the column that the clock opens, with volume, brightness, the battery, Dark Mode, contrast and motion.
  - The notice after a power cut stays until it is closed: it is the fourth on the list of those that do.
- 2026-12-26T20:41Z The second step has begun: the desktop's own notices, banners and Do Not Disturb (T1781). Until the owner has said how long a notice is kept, it is a week, one value in the code.
- 2026-12-27T13:27Z answered: option 1 (A week, then it goes by itself); Let's make sure that apps have ways to clear notifications. When I open a conversation in Slack, it should clear the notifications for that conversation since they're not relevant anymore. Also, we should keep an archive of dismissed notifications, like on Android, so they can still be found for a little longer (unless removed by the app of course).
- 2026-12-27T13:32Z The owner's answer is recorded as D256: a week, then it goes by itself, which is what is built. Apps take their own back when they no longer matter: the receiver follows the standard call for it (T1832), and real apps are tried on an image, a chat program among them. Finding a cleared one again is a design of its own, with a preview for the owner (T2072).
