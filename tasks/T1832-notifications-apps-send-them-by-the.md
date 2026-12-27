---
id: T1832
title: Notifications: apps send them, by the portal
status: in-progress
owner: t1832-app-notices
area: kit
created: 2026-12-26
updated: 2026-12-26T23:45Z
parent: T1599
---

## Goal

The desktop shows notices of its own now (T1781). An app cannot send one yet: a message that arrives or a download that is done says nothing.

Example: a chat app gets a message while the person writes a letter. A banner shows the app's icon, the sender and the first line, and goes after a few seconds. The notice stays in the column. A press on it opens the app.

The design is `kit/docs/proposals/notifications-and-controls.md`, step 3 of its section 9: title and text, and a press opens the app. Buttons, pictures and an app that is not running are step 4.

An app sends nothing before the person has said yes. The base keeps that answer (T1733).

## Done when

- [ ] A receiver of its own takes notifications by the portal, and every limit of the page's section 4 is held; each seen red
- [ ] It shows nothing of an app whose notifications the person has not allowed, and nothing when it cannot be told
- [ ] The notices stand in the same column and banners as the desktop's own, under the installed app's name and icon, and a press opens the app
- [ ] A flood, a receiver that ends, a desktop that ends and a full disk each cost no more than the page says
- [ ] The one question about notifications is a notice with two buttons that never takes the keyboard
- [ ] Both outside readers have read the service, and their points are judged
- [ ] Seen on an image with a real Flatpak app

## Log

- 2026-12-26T23:03Z assigned: t1832-app-notices
- 2026-12-26T23:03Z started
- 2026-12-26T23:12Z Trials for the design page, before any product code. Two of three are done.
  - The portal's real front end (1.22.2) before a stand-in for our receiver, hosted job gh-52022727829. It stopped partway by a fault in the trial's own script; what ran before that counts.
  - The front end answers the app at once, whether the receiver is slow, errs or ends. So an app learns nothing from it.
  - Of 300 notices each taken back at once, 80 were taken back before they were added. The receiver has to remember a taking back that comes first.
  - It passes on a title of 1 MB, an id of 300 bytes and control characters as they are. Broken markup and an unknown priority it refuses itself.
  - The front end starts the receiver at its own start and reads two properties from it.
  - Who can enter the session's control group: a program of the person's service manager is refused there, and can move about inside its own manager's groups. Tried in a Linux machine on a group of root's, not on the image.
  - The first trial is repaired and runs again, with the image's older version if it can be had, and with a receiver that hangs at its start.
- 2026-12-26T23:24Z The design page is on kit/t1832-app-notices: desktop/portal/docs/notifications.md, 135 lines. It waits for the coordinator's word, and there is no product code.
  - The front end trial ran whole with 1.21.1 and 1.22.2 (hosted job gh-52023221970). The image's 1.22.1 could not be had there.
  - A receiver that does not get its name at the front end's start makes the front end's first answer take 25 seconds. Its start has to be quick and need nothing.
  - One point of the entry before is taken back: the receiver does not remember a taking back that comes first. The order changed only for calls sent without waiting for an answer, in none of 1,200 with one. To remember it would lose the notice of an app that takes one back and sends it anew.
  - The flood trial (gh-52023723781) did not reach its end in either version. What it printed before that is used on the page: with one app flooding, another caller waited 2 ms for small notices and some 95 ms for notices of 500 KB.
  - Not tried: anything on the image, rouge-answers reached from the program's unit, and the session's control group itself.
- 2026-12-26T23:28Z The design page is read and agreed (desktop/portal/docs/notifications.md on the branch): a second program of the portal's package with a unit of its own, no helper in between, and it stays for the session. The base's coordinator agrees with its part. Code begins: the receiver first, then the desktop's side against a stand-in; both outside readers before either lands.
- 2026-12-26T23:45Z The page is accepted by the coordinator, with its answers in it. Work goes on in the order of its section 6.
  - Step 1 is on the branch (a2b3650d9, 5cc349ec3): how rouge-portal reads from the bus is shared with a second program, and rouge-portal has the watchdog of our other services.
  - Checked in the hosted job gh-52025035057: check.py 93 of 93 with the real front end. dialogs.py passed 271 and awake.py 86, each with one step that did not run through in the container (no FUSE there, and it seems no sandbox).
  - By the person's own service manager (test/unit.py): 9 of 9. A program that stands still is ended after the allowed time and started again. Without the watchdog, and without its sign of life, the checks fail.
  - Step 2, the program itself, compiles; its unit tests and clippy pass. Its behavior checks are running.
