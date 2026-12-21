---
id: T010
title: Task board: the tool and the app
status: done
owner: task board agent
area: kit
created: 2026-12-16
updated: 2026-12-17T01:28Z
---

## Goal

The owner: "I want to build a mini software factory type dashboard": a `tasks/` folder of files in a standard format, an app built with our framework that watches the folder and shows each task's status, and a rule that agents keep their task file current (D77, spec 14).

## Done when

- [x] `tools/task` built, tested and on `main`.
- [x] The board seeded with the work in flight.
- [x] The app `kit/apps/tasks`: a list grouped by status and the selected task's details; watches the folder.
- [x] Opens on the owner's Mac with one command, checked by the orchestrator.
- [x] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T22:45Z started
- 2026-12-16T22:45Z checked: `tools/task` built, tested and on `main`.
- 2026-12-16T22:45Z checked: The board seeded with the work in flight.
- 2026-12-16T22:45Z tool on main (14 tests); board seeded by the orchestrator; the app is being built
- 2026-12-16T22:46Z tool landed on main; starting the app (kit/apps/tasks): data layer, grouped list, details, watch
- 2026-12-16T22:47Z the owner agreed to four groups in the app's list: waiting on the owner, in progress, queued, done (spec 14 updated)
- 2026-12-16T22:47Z plan: groups Needs Attention (broken files), Waiting on You, In Progress, Queued, Done; data in in-memory SQLite through live queries
- 2026-12-16T23:09Z data layer committed (0930149): parser, Markdown blocks, SQLite store, folder watch; 20 unit tests pass in the build machine; typecheck clean
- 2026-12-16T23:39Z next after the app runs: answering a choice from the app (T036); not part of this task
- 2026-12-16T23:48Z app built (7756e4d, 6524f80): behaviour checks 33/33 pass in a headless session, the watch included (start, log, block, done, delete, rename, a file in two halves: no broken or half-updated frame);
  - canvas snapshots light/dark at 1x and 2x pass their checks; tried on a copy of the real board
- 2026-12-17T00:05Z app ready for the orchestrator's check: commits 0930149, 7756e4d, 6524f80 on the agent's branch; typecheck, 20 unit tests, 33 behaviour checks, canvas snapshots at 1x and 2x pass;
  - dev/open and dev/stop tried on Linux; open-mac and stop-mac not run (no Mac access)
- 2026-12-17T00:08Z agent reports the app done on Linux (20 unit tests, 33 behaviour checks, snapshots); macOS scripts untested; applied on the orchestrator's branch, check and first open on the Mac next
- 2026-12-17T00:11Z follow-up commit bcbf852: start on the first task as drawn with the list at its top; log lines show local friendly times; typecheck, 21 unit tests, 34 behaviour checks and the canvas snapshots pass
- 2026-12-17T00:16Z orchestrator's check on Linux passed (clean install, type check, npm test, 35 app behaviour checks, 3 entries at both scales); landed on main as b363d19..bfac9ca; first open on the Mac next
- 2026-12-17T00:21Z checked: The app `kit/apps/tasks`: a list grouped by status and the selected task's details; watches the folder.
- 2026-12-17T00:21Z checked: Opens on the owner's Mac with one command, checked by the orchestrator.
- 2026-12-17T00:21Z first open on the owner's Mac by the orchestrator: open-mac works (first frame 864 ms after launch), shows the real board (36 tasks), and follows tools/task changes live in the drawn window.
  - Defect found: after T007, T008 and T025 were marked done, the drawn group header read In Progress 5 while the inspect tree still read "In Progress, 8 tasks" (stale labels in the tree)
- 2026-12-17T00:32Z stale header label (seen on macOS): not reproduced on Linux (fixture and real-board copies, header in view and below the fold, a burst of three done, read after 1 s and 4 s);
  - the app gives the new label on every pass; behaviour checks now read all header labels from the tree after each watch change (commit 94daf5d)
- 2026-12-17T00:33Z the stale header label on the Mac is explained: the app was opened in the background, an occluded window does not draw, and the inspect tree reflects the last drawn frame;
  - a snapshot request forces a frame and the tree then matches. Not a defect of the app.
  - Follow-up for the backend: the tree request should apply pending updates first
- 2026-12-17T01:28Z checked: `tools/task` built, tested and on `main`.
- 2026-12-17T01:28Z checked: The board seeded with the work in flight.
- 2026-12-17T01:28Z checked: The app `kit/apps/tasks`: a list grouped by status and the selected task's details; watches the folder.
- 2026-12-17T01:28Z checked: Opens on the owner's Mac with one command, checked by the orchestrator.
- 2026-12-17T01:28Z checked: Checked by the orchestrator and on `main`.
- 2026-12-17T01:28Z done

## Result

The Tasks app (kit/apps/tasks) watches tasks/ and shows a list and details; on main and running on the owner's Mac. Its next steps are T039.
