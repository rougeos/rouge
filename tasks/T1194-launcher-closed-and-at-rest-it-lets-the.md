---
id: T1194
title: Launcher: closed and at rest, it lets the screen draw one frame
status: done
owner: t1185-launcher-scale
area: kit
created: 2026-12-24
updated: 2026-12-24T05:05Z
---

## Goal

The check launcher.draws-nothing-at-rest was red once on main (run 51491335384, behaviour-2 on arm64). In 2 seconds with the launcher closed, the screen drew 1 frame more: 19, then 20.

Three other runs of the same code read no frame. So something asks for a frame at a moment that depends on timing.

A frame at rest costs battery, and here it means that something still happens after the launcher has closed.

The second figure of the check, the app's own frames, stays 0 whatever happens: a program with desktop surfaces does not count there. So half of the check judges nothing today.

## Done when

- [x] The cause of the one frame is shown by a trace of what asked for it, on the code of main, and not by guessing.
- [x] It is repaired where it comes from; or, if the frame is right, the check says what it allows and why.
- [x] The app's half of the check counts frames that a program with desktop surfaces really draws, and is seen to fail when the launcher draws at rest.
- [x] Twenty runs of the part in a row are green, pinned to 2 and to 4 processors.

## Log

- 2026-12-24T03:02Z started
- 2026-12-24T03:03Z Read on main: the bar wakes once a minute (apps/shell-menubar/src/minute.ts), and the program's frames are not counted by the check. To be shown or ruled out by a trace.
  - Two hosted jobs on 1bebaac78: a compositor traced in the job only (who asked for a frame, which surface committed), 100 windows of 2 s at rest and 3 started just before a minute, pinned to 2 and to 4 processors.
- 2026-12-24T03:18Z Shown by the trace (gh-51497386752 on 2 processors, gh-51497399155 on 4): in 206 windows at rest, 11 had a frame, all at a new minute + 56 ms, each asked by the menu bar's commit; no other surface committed. The failing run on main (51491335384) had its window from about 02:56:58.6 to 02:57:00.6 by its log: a minute began in it. So the frame is right: the bar's clock.
- 2026-12-24T03:44Z Head a442c63d7. The frame is the bar's clock. The check now allows that frame and counts the program's surfaces too.
  - With a panel drawing at rest it failed, on the program's figure alone (gh-51499231217).
  - The first 2x20 runs (gh-51499189596, gh-51499210964) passed the rest check 40 times but stopped later on a name I had reused in the script. Repaired.
  - 2x20 runs again: gh-51502995044 (2 processors), gh-51503013673 (4).
- 2026-12-24T04:18Z checked: The cause of the one frame is shown by a trace of what asked for it, on the code of main, and not by guessing.
- 2026-12-24T04:18Z checked: It is repaired where it comes from; or, if the frame is right, the check says what it allows and why.
- 2026-12-24T04:18Z checked: The app's half of the check counts frames that a program with desktop surfaces really draws, and is seen to fail when the launcher draws at rest.
- 2026-12-24T04:18Z checked: Twenty runs of the part in a row are green, pinned to 2 and to 4 processors.
- 2026-12-24T04:18Z Done at a442c63d7: 20 of 20 runs green on 2 processors (gh-51502995044) and on 4 (gh-51503013673), 22 checks each.
  - None of these 40 began a minute during the rest check. That case was forced in gh-51499231217, and came by chance in three of the earlier 40 runs, all passing.
  - Not run: the whole kit workflow, x86_64, macOS.
  - For the coordinator: the seventh tree already has the repair.
- 2026-12-24T04:19Z Accepted by the coordinator: 20 of 20 on 2 and on 4 processors, both read. The check is in the seventh tree, with the name repaired there; the task closes when the tree lands.
- 2026-12-24T04:19Z blocked: waits for the seventh tree's landing
- 2026-12-24T05:05Z done

## Result

On main in 9a8bb4826: the one frame was the menu bar's clock at a new minute. The check allows it and counts the program's own surfaces; twenty runs of twenty on 2 and on 4 processors; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
