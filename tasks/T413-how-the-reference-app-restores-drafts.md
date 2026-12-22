---
id: T413
title: How the reference app restores drafts and windows
status: done
owner: reference restoration agent
area: apps
created: 2026-12-22
updated: 2026-12-22T04:21Z
parent: T412
---

## Goal

Trace current working state from local changes to reopen. Identify useful patterns and gaps for drafts, layout and placement. The reference stays read only.

## Done when

- [x] Report observations and limits to the coordinator without private details.

## Log

- 2026-12-22T04:16Z started
- 2026-12-22T04:16Z Completed the read-only review. Recommend distinct lifetimes for recoverable work, layout preferences and placement. Test interrupted edits, failed saves, immediate quit and changed displays before promising recovery.
  - Sent the coordinator private source pointers. No builds or runtime verification.
- 2026-12-22T04:16Z checked: Report observations and limits to the coordinator without private details.
- 2026-12-22T04:21Z done

## Result

Reviewed the reference code for windows, panel preferences and draft commits. Spec 10 records the patterns and the limits of delayed saves.
