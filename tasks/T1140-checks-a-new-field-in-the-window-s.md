---
id: T1140
title: Checks: a new field in the window's report is told in a minute, not at the end of a run
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T00:45Z
---

## Goal

`tasks.title-bar-window-reported` was red on seven branches in three days (T1127). It was right each time: it compares the window's whole report, and each branch had added a field to that report which the check did not know.

It is not a check that fails by chance. What it costs is that the answer comes at the end of a run, 16 to 34 minutes after its start, for something a unit test could say.

The runs:

- 50725122934, kit/t258-shape: `shaped`
- 50943624123, kit/t042-rebase: `drawnOn`
- 51212582976, kit/t535-overlay-surfaces: `inactive`
- 51240118790, kit/t530-material-app: `material`
- 51364761453, kit/t858-work-under-way: `closable`, `minimizable`, `buttons`
- 51367778427, kit/t858-quit-question: the same
- 51451932846, kit/t820-ground: `id`, `title`

The check is in `kit/apps/tasks/test/behaviour.py`.

## Done when

- [ ] A change that adds a field to the window's report is told so by a check that answers within the unit tests' time, not at the end of the behavior shards
- [ ] The Tasks app's check judges what the title bar's request changes in that report, and still fails when the request changes anything else
