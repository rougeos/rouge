---
id: T1208
title: Files — Rehearse access to Home using temporary window state
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:48Z
parent: T1206
---

## Goal

Check whether the existing browser controller can run on a private in-memory database when it cannot save a fresh window. Use the failures measured in T1206. Keep this an isolated experiment with generated data.

Compare access to Home and a named folder, closing and reopening, and the effect on any saved windows. Keep explicit restore separate. No new policy, production code or visual design.

## Done when

- [ ] Try both initial database setup and a refused insert in an existing session. Explain where an in-memory alternative can be selected without a second queue, a second launch listener or a second browser implementation.
- [ ] Check that existing saved rows and real file operations remain separate. Account for cancellation, dialogs, recovery, shutdown and outstanding handoffs. Provide a repeatable comparison and the smallest safe scope.

## Log

- 2026-12-24T03:48Z started
