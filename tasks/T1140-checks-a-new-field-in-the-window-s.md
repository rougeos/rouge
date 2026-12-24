---
id: T1140
title: Checks: a new field in the window's report is told in a minute, not at the end of a run
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-24
updated: 2026-12-24T04:19Z
blocked: Work finished and accepted. Waits for the joint tree's run and its landing by the coordinator; the run is also the first to have the new test in the workflow's unit job.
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

- [x] A change that adds a field to the window's report is told so by a check that answers within the unit tests' time, not at the end of the behavior shards
- [x] The Tasks app's check judges what the title bar's request changes in that report, and still fails when the request changes anything else

## Log

- 2026-12-24T01:28Z assigned: t298-bar-pictures
- 2026-12-24T01:28Z started
- 2026-12-24T01:31Z Written on kit/t1140-report-fields (2e3b735a1), from kit/joint-g0; one hosted job of the Tasks app's behavior checks is running for it (gh-51483168732).
  - A plain Node test, packages/inspect/test/windowReport.test.mjs, reads the report's fields from the backend's source and holds them to a list that names the check judging each. No build, no window: 0.2 s on its own.
  - Shown failing: with one field added to the report in window.rs, it names the field and says where to add it; the source was put back after.
  - docs/backend.md must name every field too. Eight of the fifteen were missing there; they are written now.
  - The Tasks app's check compares the two windows' reports with each other: only what was asked may differ. Tried over made-up reports: it passes with a new field that is the same in both windows, and fails when the request changes a new field, a known field, or is not reported.
- 2026-12-24T01:40Z The hosted job passed (gh-51483168732, arm64, on 2e3b735a1): the plain test's four checks pass in 0.25 s, and the Tasks app's behavior checks have no FAIL, UNJUDGED or WAIT line.
  - On the real report, `titleBar` is the one field the request changes.
  - Not seen in the workflow itself: the new test runs there with the unit job's npm test, on the joint tree's next run.
- 2026-12-24T01:40Z checked: A change that adds a field to the window's report is told so by a check that answers within the unit tests' time, not at the end of the behavior shards
- 2026-12-24T01:40Z checked: The Tasks app's check judges what the title bar's request changes in that report, and still fails when the request changes anything else
- 2026-12-24T02:39Z Accepted by the coordinator and in the joint tree (d2bd2d65c), unchanged; its four checks pass there.
- 2026-12-24T04:19Z blocked: Work finished and accepted. Waits for the joint tree's run and its landing by the coordinator; the run is also the first to have the new test in the workflow's unit job.
