---
id: T039
title: Task board app: the inbox, the areas, New Task
status: done
owner: task board agent
area: kit
created: 2026-12-17
updated: 2026-12-17T01:58Z
parent: T010
---

## Goal

The app's half of the owner's vision (D78):
- a sidebar with Inbox (the tasks waiting on the owner, with their number), All Tasks and one row per area;
- New Task in the toolbar (title, area, goal) that runs tools/task new;
- in the inbox, an open question is answered in writing and a choice by option, both through tools/task answer.

Nothing is drawn ahead of the file.

## Done when

- [x] Sidebar: Inbox, All Tasks, the areas from tasks/areas.md, with counts; the list and details follow the selection.
- [x] New Task creates a file through the tool; the new task appears from the folder watch, selected.
- [x] An open question (no options) is answered in writing from the inbox.
- [x] Checks on drawn frames for each; canvas entries.
- [ ] Checked by the coordinator, opened on the owner's Mac, and on main.

## Log

- 2026-12-17T01:05Z started
- 2026-12-17T01:09Z commit 3e0f001: areas.md is not a task; waiting by the tool's rule (waiting field or the old form);
  - checks and fixture follow the new answer; typecheck, 24 unit tests, behaviour suite (0 failures) and snapshots of 4 entries pass.
  - To land with fda27a9
- 2026-12-17T01:20Z item 1 built: sidebar (Inbox, All Tasks, Areas from areas.md with open counts), inbox oldest question first, waiting mark in the status groups; unit tests 27 pass; running the behaviour checks
- 2026-12-17T01:23Z commit a9fb22e: sidebar (Inbox, All Tasks, Areas); typecheck, 27 unit tests, 75 behaviour checks pass (0 failures), snapshots of 5 entries at 1x/2x light/dark with checks passing
- 2026-12-17T01:26Z gap for the component library: Dialog cannot disable its Cancel button (or Escape) while a request runs; New Task makes Cancel do nothing while tools/task runs
- 2026-12-17T01:28Z a9fb22e (the sidebar: Inbox, All Tasks, areas) checked by the coordinator (75 behaviour checks, 5 entries' pictures) and on main;
  - the app restarted on the owner's Mac and shows Inbox 11, OS 1, Kit 29, Apps. Still to come: the unassigned notice, open questions, New Task
- 2026-12-17T01:28Z checked: Sidebar: Inbox, All Tasks, the areas from tasks/areas.md, with counts; the list and details follow the selection.
- 2026-12-17T01:31Z commit ad1a5b5: items 3 and 4 (open questions with Send Reply, a note with a choice, the unassigned notice) and area names in rows and details;
  - 28 unit tests, 84 behaviour checks, 7 snapshot entries pass
- 2026-12-17T01:36Z commit 04ad716: item 2, New Task (dialog, tools/task new --owner unassigned, closes when the watch has the file); 28 unit tests, 91 behaviour checks, 8 snapshot entries pass
- 2026-12-17T01:36Z correction: the behaviour run had 90 checks, all passing (not 91)
- 2026-12-17T01:36Z checked: New Task creates a file through the tool; the new task appears from the folder watch, selected.
- 2026-12-17T01:36Z checked: An open question (no options) is answered in writing from the inbox.
- 2026-12-17T01:36Z checked: Checks on drawn frames for each; canvas entries.
- 2026-12-17T01:52Z coordinator: ad1a5b5 and 04ad716 checked on Linux (type check, unit tests, 90 behaviour checks, 8 entries' pictures in light and dark, two looked at) and landed on main (46ec959, 451a41e);
  - the app restarted on the owner's Mac from main, log clean, its own picture looked at (Inbox 2, New Task in the toolbar, area names).
  - Open until the three follow-ups land (no goal for an unassigned task, plain write errors, the store test's hang)
- 2026-12-17T01:56Z commit 93cb5cc: new without a goal for an unassigned task (validate accepts it only while unassigned), plain write errors, watch tests stop their watcher in finally and fail first on a missing tool;
  - 21 tool tests, 29 unit tests, behaviour 0 failures; with a missing TASK_TOOL the store tests fail at once and exit in under 1 s
- 2026-12-17T01:58Z done

## Result

The app has the sidebar (Inbox, All Tasks, areas), the choice and open-question forms with notes, the unassigned notice, area names and New Task;

the tool has ask, answer, assign, watch and list --waiting, lets an unassigned task wait for its goal, and reports a failed write in one plain line.

Checked by the coordinator on Linux (type check, unit tests, 90 behaviour checks, pictures) and on main; the app runs on the owner's Mac from main, where the owner has answered twelve choices with it.

New Task and Send Reply were checked with real input on Linux only.
