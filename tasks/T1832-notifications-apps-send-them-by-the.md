---
id: T1832
title: Notifications: apps send them, by the portal
status: in-progress
owner: t1832-app-notices
area: kit
created: 2026-12-26
updated: 2026-12-28T02:38Z
blocked: Steps 1 to 3 are on main. Step 5 (the units) is the base's, and the notices' own place in the column (steps 4 and 6) follows it; then a try on an image with a real Flatpak app.
parent: T1599
---

## Goal

The desktop shows notices of its own now (T1781). An app cannot send one yet: a message that arrives or a download that is done says nothing.

Example: a chat app gets a message while the person writes a letter. A banner shows the app's icon, the sender and the first line, and goes after a few seconds. The notice stays in the column. A press on it opens the app.

The design is `kit/docs/proposals/notifications-and-controls.md`, step 3 of its section 9: title and text, and a press opens the app. Buttons, pictures and an app that is not running are step 4.

An app sends nothing before the person has said yes. The base keeps that answer (T1733).

## Done when

- [x] A receiver of its own takes notifications by the portal, and every limit of the page's section 4 is held; each seen red
- [x] It shows nothing of an app whose notifications the person has not allowed, and nothing when it cannot be told
- [ ] The notices stand in the same column and banners as the desktop's own, under the installed app's name and icon, and a press opens the app
- [x] A flood, a receiver that ends, a desktop that ends and a full disk each cost no more than the page says
- [ ] The one question about notifications is a notice with two buttons that never takes the keyboard
- [x] Both outside readers have read the service, and their points are judged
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
- 2026-12-27T00:11Z Step 2 is done on the branch and waits for the coordinator's reading: rouge-portal-notices, the program that takes the notifications of apps (desktop/portal/src/bin/rouge-portal-notices). Nothing installs or starts it.
  - Checked in the hosted job gh-52028791429 (arm64): 107 unit tests, clippy, test/notices.py 83 of 83 with the real front end 1.22.2, check.py 93 of 93, awake.py 84 of 84 without its sandbox step.
  - By the person's own service manager (test/unit.py): 27 of 27. The bus and the socket each start it, a program of the person's is let in, one in the scope of a sandboxed app is refused.
  - A program that dies at every start with a call waiting: the call is closed after 0.4 to 0.7 s, by systemd's own limit on starts. The next call is refused at once, and the next notice brings both back.
  - 39 faults put in one at a time, each seen red (gh-52027696808 and gh-52029142581), and two more with the service manager. Two were not seen at first: one line guarded against nothing and is gone, one check was too weak and is repaired.
  - A flood of 5,300 notices of one app: 6 MB at most, another app's notice still shown, the newest at the minute's end.
  - Not run: the new step in the workflow, with its older front end; x86_64; the image, with the real rouge-answers.
- 2026-12-27T00:27Z Step 2, the coordinator's point after reading it whole: past 60 a minute, a notice that still waited here was shown although its app had taken it back. Repaired (ea0a734f0).
  - What is held goes first, always; the count limits only the word to the desktop.
  - Hosted run gh-52030851168: 33 unit tests, clippy, notices.py without the front end; the old order put back is seen red.
  - Step 3, the desktop's side, is begun. Found on the way: the first list of apps the helper gives has the image's own alone, and does not say so. Taken as whole, it would delete every Flatpak app's notices at each start. So the list gets a word that says when it is whole.
- 2026-12-27T00:35Z The first outside reader has read the receiver. It declined the security part, so that rests on the second reader. Its points: one is the prompt's own fault; that a notice can be given twice after the desktop ends in the middle (the desktop's side has to know the last one it stored); that ten minutes can become eleven for one that waited out its minute; and two sentences of the page that say more than the code does. They go to the agent together with the second reader's.
- 2026-12-27T01:07Z The receiver's second round is in (5ba8ad207), and main is merged into the branch (f8cc2e3e0).
  - What it holds is counted in two halves, and the app that has the most gives way. The page has the numbers.
  - gh-52034040266, green: 114 unit tests, clippy, 83 checks with the portal's real front end, and 23 of 23 faults seen. The file dialogs' own check: 255 passed (gh-52035148637); its step `disk` cannot run on a hosted machine.
  - The desktop's side now stores how far it has taken the notices, in one write with them. Its check runs as gh-52035830210.
- 2026-12-27T01:50Z Step 3, the desktop's side, is written and pushed: 2923194ca, and main merged in: 78927577b.
  - The desktop's check is green on both types (gh-52038006892 arm64, gh-52039023373 x86_64): 44 of 44 checks of the notices under our compositor, and two faults put in at once turn exactly their two checks red. The receiver's check is green on x86_64 too (gh-52039050059): 23 of 23 faults seen.
  - These runs were before the merge. The merged head is being checked now, with the native module built from it (gh-52040363351).
  - Next: the coordinator reads step 3, then both outside readers.
- 2026-12-27T01:50Z checked: A receiver of its own takes notifications by the portal, and every limit of the page's section 4 is held; each seen red
- 2026-12-27T02:01Z The coordinator has read step 3; both outside readers have it at 78927577b. The coordinator's own five points are in: 33b834b89.
  - What a call changes in the notices is one write and one telling of the screen, also when 500 are seen or cleared at once.
  - A notice that cannot be stored no longer ends the fetching. It comes again, and after two failures it is left out by itself.
  - After half a minute without a whole list of apps the log says why no notice comes. The page has the two limits the coordinator agreed to.
  - Checked by unit tests: 50 of 50, and 63 faults put in one at a time, all seen. Not run on Linux yet: the next whole run waits for the readers' points.
- 2026-12-27T02:02Z The check of the merged head (gh-52040363351, arm64, 78927577b) ended red. All of the notices is green in it, 44 of 44.
  - Red are two scenarios of T1806's check, which I had added to the job. They need a test app that my script did not build; the script is corrected.
  - That is read and not yet shown by a run: the next whole run, after the readers' points, shows it.
- 2026-12-27T02:24Z Both outside readers have read step 3, and what the coordinator took from it is in: e232c9137, with main merged in.
  - On Linux it is green (gh-52042445778, arm64): 44 of 44 checks of the notices. T1806's check is whole there, 13 of 13, so the red of before was the test app that my job had not built.
  - The whole runs of kit and of the desktop's workflow, x86_64 included, are under way on kit/t1832-app-notices-whole (the same tree).
- 2026-12-27T03:17Z Both whole runs are green on both types: kit 52043943149 and desktop 52043778533, on the tree of e232c9137.
  - The notices' check is 44 of 44 on both. The portal's new step ran there for the first time: 83 checks with an older front end (1.18.4).
  - Some lines of the column's own motion check were not judged, for too few frames. On arm64 they are the same as on main.
  - Next: when the thirty-sixth build is on main, merge it, run the own checks once more and hand in the head for the thirty-seventh.
- 2026-12-27T03:17Z checked: Both outside readers have read the service, and their points are judged
- 2026-12-27T03:31Z The thirty-sixth build is merged in: 559e79ff7. One conflict, in the change log; both sides are kept.
  - The portal's part is the same, byte for byte, as in the whole run of before. The desktop's part is being checked on both types: gh-52051043231 (arm64) and gh-52051061944 (x86_64).
- 2026-12-27T03:43Z Handed in for the thirty-seventh build: 559e79ff7, with the thirty-sixth merged in.
  - The desktop's check is green on both types (gh-52051043231 arm64, gh-52051061944 x86_64): 44 of 44 for the notices, 13 of 13 for the apps that start again.
  - Not seen yet: the image, with the real programs on both sides and a real Flatpak app. That is steps 5 and 6.
- 2026-12-27T06:07Z checked: It shows nothing of an app whose notifications the person has not allowed, and nothing when it cannot be told
- 2026-12-27T06:07Z checked: A flood, a receiver that ends, a desktop that ends and a full disk each cost no more than the page says
- 2026-12-27T13:32Z From the owner's answer on T1599 (D256): "When I open a conversation in Slack, it should clear the notifications for that conversation since they're not relevant anymore." So the try on an image includes a chat program built on Electron, and shows whether its taking back reaches the receiver.
- 2026-12-28T02:38Z blocked: Steps 1 to 3 are on main. Step 5 (the units) is the base's, and the notices' own place in the column (steps 4 and 6) follows it; then a try on an image with a real Flatpak app.
