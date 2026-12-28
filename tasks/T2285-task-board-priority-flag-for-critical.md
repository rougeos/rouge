---
id: T2285
title: Task board: priority flag for critical-path tasks (lead-coordinator only)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T02:34Z
---

## Goal

The owner requested on 2026-12-27 a priority flag on tasks so that critical-path items appear at the top of the Tasks app and the owner can unblock them first.

Only lead-coordinator is allowed to mark or clear a task as priority. Other coordinators may request priority from lead-coordinator over agentcom.

Add an optional front-matter field `priority: high` (absent when normal) and `tools/task priority ID [--clear] --by lead-coordinator`, guarded like `done --by coordinator`. Log `priority: high` or `priority: cleared` and update `updated`.

Expose `priority` in `tools/task inbox` (text and `--json`) and `tools/task list`, sorting priority items first (oldest first within priority, then normal items oldest first). Update `kit/apps/tasks` so priority tasks appear at the top of Inbox and task groups with a clear visual marker.

If helpful to unblock tagging sooner, the `tools/task` CLI and spec change can land first while the Tasks app UI follows right behind.

## Done when

- [ ] tools/task priority ID [--clear] --by lead-coordinator sets or clears priority: high, refuses without --by lead-coordinator, validates the field, and sorts priority tasks first in inbox and list, with unit tests in tools/task_test.py.
- [ ] The Tasks app (kit/apps/tasks) sorts priority: high tasks to the top of Inbox and status groups with a clear, subtle priority indicator following kit/docs/component-style.md.
- [ ] specs/14-task-board.md documents the priority field, CLI command, and rule that only lead-coordinator sets it.
- [ ] Verified and landed on main.
