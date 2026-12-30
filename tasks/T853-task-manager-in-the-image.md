---
id: T853
title: Task Manager in the image
status: done
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-29T20:47Z
---

## Goal

Task Manager ships with the desktop, in the image, like Files and Settings.

The owner, 2026-12-23, answering T787 with the first option: "Ship with the desktop and read this account's app usage directly."

It reads the processor and memory use of this account's running apps from the kernel's groups, with Kit's source (T788). It needs no service and no right of its own. What is read beyond the account's apps, and ending an app, stay open (Q503).

## Done when

- [x] Task Manager is among the image's apps, with its entry and its icon, in the desktop's pin that first has it
- [x] In the image, it shows a running installed app and an app of the image with figures that agree with the service manager's
- [x] It shows only the signed-in account's own apps, shown by a test with two people signed in

## Log

- 2026-12-24T08:26Z Waits for Apps: the window is still in its design round (T506); on main there is only the part that reads the figures. Apps says when the program, its entry and its icon are on main; then it goes into the next pin.
- 2026-12-28T16:14Z reworded item 3 of 'Done when'; it was: It cannot read another signed-in account's apps, shown by a test
- 2026-12-28T16:14Z assigned: os-coordinator
- 2026-12-28T16:14Z Task Manager comes with the desktop's sixty-fifth version. The image takes it as it takes Settings, in the first joint branch with that version.
  - The third point is worded as what can hold: on Linux every account can read the use of every other, as on other systems. Whether ours should show it is a task of its own.
- 2026-12-28T18:43Z Agreed with Apps for the first check on an image: one helper that the portal makes (`flatpak-spawn --sandbox sleep 60`) beside an ordinary child of the app, both alive for several readings.
  - Apps writes here what Task Manager should show for each: in the total, in the count, and while the launch is uncertain.
  - It is read only; Quit and Force Quit stay off.
- 2026-12-28T18:44Z Apps expectations for the installed check (T506, T2412). Start two independent copies of the same app first. The one app row should show two processes and expand to two start times. A single launch has no count or arrow, so it would hide the difference.
  - An ordinary child stays in the parent’s control group. Its usage is already in that group. The count stays at two.
  - A portal helper in a separate scope with the same app ID contributes once to the app total. It adds no launch. While Kit cannot tie the scope to a specific launch (isLaunchUnsure), keep the app row and hide its count, arrow and all child rows. After the helper expires and the readings settle, the two original launches should reappear if both are still running.
  - Compare CPU and memory separately against apps.running for this account. Sum each matching unit once. A missing reading in any unit gives a dash for that metric. Memory is anon + kernel + shmem. A measured idle CPU can show zero. Record any unexpected scope ID or missing uncertainty flag for Kit. Both quit actions stay disabled.
- 2026-12-28T19:59Z Task Manager landed in Kit 65 on main at 3d698d72c. The app, declaration and icon in apps/task-manager match 299a272b0. The installed checks can use this pin.
- 2026-12-28T20:00Z Placed: Task Manager's element and its opening on an image are being made now, from the desktop's sixty-fifth version, for the twenty-second joint branch if they are ready in time, else the twenty-third.
- 2026-12-28T20:00Z Started by t-settings-image: branch base/task-manager from base/joint-22, element and G7 opening step first, pin a9c965b04. No push.
- 2026-12-28T20:03Z Element and G7's opening step: 0675f52bed on base/task-manager, at pin a9c965b04, not pushed, not built. own-elements check is green only with every desktop pin at a9c965b04, which the twenty-second does. Next: the figures' check, a second commit.
- 2026-12-28T20:06Z Figures' check: b0a3e909f7 on base/task-manager (second commit, for the twenty-third), not pushed, not run in a machine. Not in it: the portal helper and the two-people row, a second piece; isLaunchUnsure and apps.running are not read by themselves, only what the row shows.
- 2026-12-28T20:06Z Second piece, after the twenty-second: the portal's helper (flatpak-spawn --sandbox sleep 60) beside an ordinary child, and only this account's apps with two people signed in. The figures' check (b0a3e909f7) is read; it gets a run by hand with only=G7 on the twenty-second's TEST image first.
- 2026-12-28T20:20Z Apps found that the check of two starts could pass wrongly: both rows could match the same app. It is made stricter before it runs: two different amounts of memory, and each row matches one start and no other.
- 2026-12-28T20:23Z In the twenty-second joint branch, whose full run is 52378108775 since 20:22Z. Its rows are read when that run's tests have ended.
- 2026-12-28T22:26Z The figures' run by hand (52393862984) is red on its three figures' rows, and the fault is the test's: it started Task Manager's unit, which alone opens no window. It now opens it by its name on the bus. Not run again; the figures are not judged yet.
- 2026-12-28T22:51Z Green by hand (52398988542, G7 67 checks, none false), on the image of 52393649404.
  - A test app started twice is one row of 2 processes, 39.9 % and 208.6 MB; the service manager: 19.8 + 20.1 %, 70.7 + 137.9 MB.
  - Opened, it has two start times, 20.2 % 70.7 MB and 19.9 % 137.9 MB.
  - The figures took 13 s.
  - In the twenty-second itself (full run) the opening from the launcher and the closing are green; the figures step goes in with the twenty-third.
  - Item 2 is not ticked: the figures compared are of plain test units, not of an installed app or an app of the image.
- 2026-12-28T22:51Z checked: Task Manager is among the image's apps, with its entry and its icon, in the desktop's pin that first has it
- 2026-12-29T00:02Z On main (463cddb27f, full run 52404729987). Task Manager starts from the launcher in the development image. Its figures are checked with the twenty-third.
- 2026-12-29T02:46Z started
- 2026-12-29T02:46Z On the test PC, with the twenty-second image: the Task Manager opens from the launcher and lists the running apps, of the image and of the store. Its memory figures are the service manager's less the files kept in memory: Firefox 381.6 MB for 383, Chromium 257.7 for 256 (its two parts together), Settings 73.4 for 73, Files 91.3 for 92. The service manager's own figure for Firefox, with the files, is 966 MB.
  - Not looked at: two people signed in.
- 2026-12-29T02:46Z checked: In the image, it shows a running installed app and an app of the image with figures that agree with the service manager's
- 2026-12-29T05:01Z Quit and Force Quit are being switched on (T2544, the owner's wish of 28 December). The base needs nothing new for it.
  - When a desktop version with it is in the image, the test gets three rows: Quit closes an app that has a helper, Force Quit ends one that does not answer, and another person's programs stay as they are.
- 2026-12-29T05:25Z Apps has approved its half of Quit and Force Quit (T2544). The rows for the image wait for the desktop version that has it together with T1151.
- 2026-12-29T18:16Z Trial of Task Manager on image 28 (run 52568480452, arm64) in an own virtual machine started: making the disk.
- 2026-12-29T18:20Z The trial moved to hosted x86_64 runners (the coordinator's word): two runs on image 28 started, one for figures and two accounts, one for installed apps and Quit.
- 2026-12-29T18:41Z Figures run (52584496997) done: rows agree with the cgroups and top for test units and image apps, two accounts stay apart. The installed-apps run stopped at the first-start question; started again with that answered.
- 2026-12-29T19:05Z Apps run (52588356026): Quit answered 'Couldn't ask ... to quit' for Text Editor, Calculator and Demo, each with a window on the screen; Force Quit ended only the chosen app or copy, also a hung one, and left the other account's. Third run started for Quit, the helper and X11.
- 2026-12-29T19:21Z Trial on image 28 finished (hosted runs 52584496997, 52588356026, 52592534972).
  - FAULT, desktop (Kit): Quit answers 'Couldn't ask ... to quit' for every app tried. No app unit's control group carries user.invocation_id, which the compositor reads to find a copy's windows.
  - Seen right: Force Quit (also a hung app, with its helper, one copy of two), two accounts apart, figures against the cgroups, churn, five minutes.
  - Not tried: an X11 window (none opened), disk and network (no such columns).
- 2026-12-29T19:21Z checked: It shows only the signed-in account's own apps, shown by a test with two people signed in
- 2026-12-29T19:22Z Coordinator: tried on image 28, on virtual machines.
  - Right: the figures beside the service manager's and top's, two accounts kept apart, Force Quit (a hung app, a helper, one of two copies), many short programs, five minutes open.
  - Quit asks no app: a fault of the desktop, T2648.
  - Not tried: a window of an app that knows only X11; that comes with T919.
- 2026-12-29T19:22Z done
- 2026-12-29T20:20Z Started the Mac VM check of the Quit repair (T2648): the desktop build of run 52605515933 on an arm64 TEST image.
- 2026-12-29T20:20Z Quit is tried again tonight with the desktop's repair (T2648), on an arm64 virtual machine and without an image.
- 2026-12-29T20:32Z Mac VM (arm64, main's image of run 52568480452): the old answer seen again on the image's compositor (Quit on Settings refused). The CI compositor of run 52605515933 is now running as the session's compositor; trying Quit.
- 2026-12-29T20:36Z With the CI compositor on the Mac VM, Quit worked on Settings, on a Flatpak Calculator, and on one of two Calculator copies (the other stayed). Now the unsaved-work case.
- 2026-12-29T20:44Z Quit works with the repaired compositor (T2648) on an arm64 Mac VM of the TEST image; the image's own compositor refused it on the same VM.
  - Seen: an image app and a Flatpak app close; of two copies only the chosen one; unsaved work gets the app's question, Cancel keeps it, Discard closes.
  - A stopped app stays with 'may be saving your work' and closes once resumed; an app's helpers stay and Task Manager says so.
  - Not tried: an X11 app, real hardware, T2649's part.
- 2026-12-29T20:45Z Quit works with the desktop's 76th build on an arm64 test session: an app of the image, a Flatpak app, one of two copies, an app with unsaved words (T2648).
- 2026-12-29T20:47Z For the installed trial, from the apps' side: Cancel, then Save, and the saved text read back.
