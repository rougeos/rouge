---
id: T1864
title: Desktop: one database that drives everything the desktop draws
status: in-progress
owner: t1864-desktop-database
area: kit
created: 2026-12-27
updated: 2026-12-28T02:43Z
blocked: On main. Left is the battery in the same database, which comes with the battery's menu (T2223).
---

## Goal

Owner, in chat, 2026-12-26: "Give me a quick overview of the data architecture of the desktop itself. Can we have a single db that drives the main DE UI, including notifications, and other states we'll need?"

The owner said yes on 2026-12-27 (T1868), and D258 records it.

- One database in memory, read by every part of the desktop's one program with live queries. It holds notifications, dock pins, launcher history and the Control Center's layout, and copies of the live values (focused app, volume, battery, running apps).
- Two files behind it. One is for what a backup should keep. The other is for what notifications say, which no backup has and which may be thrown away.
- The compositor stays outside. It draws, locks and moves windows also when the desktop's program has ended, so it never waits for a database. It sends its state in, and keeps its own small file of window places.
- The system's services stay the source of truth. A change of the volume is a request to the sound service, and the database shows the value that comes back.
- Dark Mode, contrast and motion stay in the settings file that apps read too. The database has a copy.

Today only the notifications and Do Not Disturb are in SQLite. The rest is read live by each part.

## Done when

- [x] The owner has said yes to the outline below, or has changed it
- [x] A decision record says what the database holds, what stays outside of it, and why
- [ ] Every part of the desktop's program reads its state from the one database with live queries; the notifications and Do Not Disturb are moved over first
- [ ] What a backup keeps (pins, layout, launcher history) and what it must not (what notifications say) are in two files, and a broken file costs only itself
- [ ] A slow, full or broken disk never holds up a picture: seen in a check

## Log

- 2026-12-27T00:21Z The owner's answer in chat, 2026-12-26, to the outline in the goal and "Shall I go ahead on this basis?": "Ok."
  - Next: the decision record, then the notifications and Do Not Disturb are moved over first.
- 2026-12-27T00:21Z checked: The owner has said yes to the outline below, or has changed it
- 2026-12-27T00:22Z unchecked: The owner has said yes to the outline below, or has changed it
- 2026-12-27T00:22Z CORRECTION: the entry before this one is wrong. The owner did not say yes. Owner, in chat, 2026-12-26: "I did not say yes. I said to put a task in my inbox so that I can decide."
  - Nothing is decided, no record is written and no work begins. The choice goes to the owner's inbox with the one about the data of the core apps and services.
- 2026-12-27T00:22Z blocked: The owner decides it as choice 1 of T1868, which is in the inbox.
- 2026-12-27T14:15Z unblocked
- 2026-12-27T14:15Z The owner has decided it (D258): the desktop draws from one database, the compositor stays outside. This task can start: notifications and Do Not Disturb move over first, then each live value with its reader.
- 2026-12-27T18:46Z reworded the goal; it was:
  - Owner, in chat, 2026-12-26: "Give me a quick overview of the data architecture of the desktop itself. Can we have a single db that drives the main DE UI, including notifications, and other states we'll need?"
  - The coordinator's answer, which waits for the owner's word: yes.
  - One database in memory, read by every part of the desktop's one program with live queries. It holds notifications, dock pins, launcher history and the Control Center's layout, and copies of the live values (focused app, volume, battery, running apps).
  - Two files behind it. One is for what a backup should keep. The other is for what notifications say, which no backup has and which may be thrown away.
  - The compositor stays outside. It draws, locks and moves windows also when the desktop's program has ended, so it never waits for a database. It sends its state in, and keeps its own small file of window places.
  - The system's services stay the source of truth. A change of the volume is a request to the sound service, and the database shows the value that comes back.
  - Dark Mode, contrast and motion stay in the settings file that apps read too. The database has a copy.
  - Today only the notifications and Do Not Disturb are in SQLite. The rest is read live by each part.
- 2026-12-27T18:46Z checked: The owner has said yes to the outline below, or has changed it
- 2026-12-27T18:46Z checked: A decision record says what the database holds, what stays outside of it, and why
- 2026-12-27T18:47Z assigned: t1864-desktop-database
- 2026-12-27T18:47Z Step 1's brief is written: a page of two pages, then the desktop's one database as a package of its own that the notifications use; step 2 moves one live value (the sound's output) and measures it.
- 2026-12-27T18:47Z started
- 2026-12-27T18:49Z Draft of the page (kit/docs/proposals/desktop-database.md, on kit/t1864-desktop-database) and a plan sent to kit-coordinator; waiting for the answer before code.
- 2026-12-27T19:03Z Step 1 written and committed on kit/t1864-desktop-database: @rouge-kit/shell-db, notices and Do Not Disturb on it, unit checks 22 pass and 1 skipped (needs the native module); eight faults put back and each seen red. Next: hosted checks on both processor types.
- 2026-12-27T20:16Z Step 1 with the coordinator's points is on kit/t1864-desktop-database at 2f0465857.
  - arm64 gh-52158941619 and x86_64 gh-52158950366 (at e0483bbd4) pass: typecheck, shell-db 26/26, shell-notices 44/44, menu bar, Control Center, notices and desktop program parts.
  - Faults seen caught: gh-52164227326 (two processes) and gh-52164854256 (nothing written: 16 failures); eight more locally.
- 2026-12-27T20:22Z Step 1 is on main with 263f8fea7 as e0483bbd4 had it: one database in memory that the desktop draws from, with the notices and Do Not Disturb as its first tables. What was refined since (2f0465857) comes with the forty-fifth. Step 2's plan is accepted: the sound output's volume as the first live value, measured against main before anything else moves.
- 2026-12-27T21:21Z The small commit after step 1 is on main with 95865a3af.
- 2026-12-27T21:41Z Step 2 is on kit/t1864-live-values: the sound output is copied into the desktop's database and read there.
  - Checks pass on both processor types at c355938b7: gh-52166287812 and gh-52166296800.
  - Measured against main (gh-52171768721): a change's median costs about 0.2 ms more, start-up and memory are unchanged.
  - The worst of 400 changes is 5.08 ms against 2.12 and 2.89: the first change after start. That is over the 1 ms limit, so nothing further is moved.
- 2026-12-27T23:00Z Warming the write path after the first frame did not help (gh-52180700339), so it is left out again:
  - first change after start: 3.84 ms median, 4.75 worst, against 1.86 to 1.91 and 3.64 on main;
  - later changes: median 1.38 against 1.22 to 1.25, one of 288 at 5.07 ms against 2.15 at worst on main;
  - start to the first frame and memory unchanged.
  - The landing condition on later changes is missed by that one sample, so the coordinator decides. Head f5a0b7193; the whole kit run is started.
- 2026-12-27T23:37Z Step 2 is ready for the forty-seventh: kit/t1864-live-values at d79e26457.
  - The whole kit run passed on both processor types (52184945576, at f5a0b7193; the one commit since changes the page only).
  - The page states the two costs and that the coordinator accepted them.
  - No further value moves until the coordinator has seen which tables would come next.
- 2026-12-27T23:38Z Read whole and joined into the forty-seventh. Whole run 52184945576 passed on both processor types; macOS not run, no Rust changed.
  - The next live value is the battery, with the bar's battery menu (T2223).
- 2026-12-28T01:02Z The second step is on main with 1df86d3c0: the sound output's volume and mute come from the desktop's database. The whole run 52196525433 was read job by job on both processor types and macOS, with none red; the desktop's own run 52194160182 too.
  - Next is the battery, with its menu (T2223).
- 2026-12-28T02:43Z blocked: On main. Left is the battery in the same database, which comes with the battery's menu (T2223).
