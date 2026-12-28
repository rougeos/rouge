---
id: T853
title: Task Manager in the image
status: queued
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-28T18:44Z
---

## Goal

Task Manager ships with the desktop, in the image, like Files and Settings.

The owner, 2026-12-23, answering T787 with the first option: "Ship with the desktop and read this account's app usage directly."

It reads the processor and memory use of this account's running apps from the kernel's groups, with Kit's source (T788). It needs no service and no right of its own. What is read beyond the account's apps, and ending an app, stay open (Q503).

## Done when

- [ ] Task Manager is among the image's apps, with its entry and its icon, in the desktop's pin that first has it
- [ ] In the image, it shows a running installed app and an app of the image with figures that agree with the service manager's
- [ ] It shows only the signed-in account's own apps, shown by a test with two people signed in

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
