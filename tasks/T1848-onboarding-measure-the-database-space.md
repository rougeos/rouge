---
id: T1848
title: Onboarding — Measure the database space for setup progress
status: in-progress
owner: Onboarding progress agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:41Z
parent: T497
---

## Goal

The first setup has a 1 MiB progress directory (OS T1757). T1845 measured a standalone record. Check how much room the framework database needs for the same generated choices before anyone relies on it to restore work across restarts (D501).

Measure the whole directory, including the journal, shared memory and any lock. Keep account inputs and computer settings out of the trial. Leave the choice of a storage format open.

## Done when

- [ ] Compare opening the database, the first review, repeated edits and a restart. Measure both the highest observed usage while open and what remains after closing. Include a reader held across writes if the framework allows it.
- [ ] Use the shipped framework interfaces where available. Distinguish any stand-in from the framework, compare with the OS allowance and supply a replay and limits. Do not change the installed system or app.

## Log

- 2026-12-26T23:41Z started
