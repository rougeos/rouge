---
id: T039
title: Task board app: the inbox, the areas, New Task
status: in-progress
owner: task board agent
area: kit
created: 2026-12-17
updated: 2026-12-17T01:20Z
parent: T010
---

## Goal

The app's half of the owner's vision (D78): a sidebar with Inbox (the tasks waiting on the owner, with their number), All Tasks and one row per area; New Task in the toolbar (title, area, goal) that runs tools/task new; in the inbox, an open question is answered in writing and a choice by option, both through tools/task answer. Nothing is drawn ahead of the file.

## Done when

- [ ] Sidebar: Inbox, All Tasks, the areas from tasks/areas.md, with counts; the list and details follow the selection.
- [ ] New Task creates a file through the tool; the new task appears from the folder watch, selected.
- [ ] An open question (no options) is answered in writing from the inbox.
- [ ] Checks on drawn frames for each; canvas entries.
- [ ] Checked by the coordinator, opened on the owner's Mac, and on main.

## Log

- 2026-12-17T01:05Z started
- 2026-12-17T01:09Z commit 3e0f001: areas.md is not a task; waiting by the tool's rule (waiting field or the old form); checks and fixture follow the new answer; typecheck, 24 unit tests, behaviour suite (0 failures) and snapshots of 4 entries pass. To land with fda27a9
- 2026-12-17T01:20Z item 1 built: sidebar (Inbox, All Tasks, Areas from areas.md with open counts), inbox oldest question first, waiting mark in the status groups; unit tests 27 pass; running the behaviour checks
