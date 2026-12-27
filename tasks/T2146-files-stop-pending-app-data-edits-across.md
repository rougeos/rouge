---
id: T2146
title: Files — Stop pending app data edits across open windows
status: in-progress
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T17:14Z
parent: T771
---

## Goal

Try the T1607 and T2144 own-account reading with the Files queue. Use generated rows, a recording producer and the action checks from T1867. Keep the D535 recovery copy separate from changes to app data.

No real accounts, service calls, file operations or UI changes.

## Done when

- [ ] With two views check off, lost reading, rapid off and on and a different account revision during preparation, claim, conflict, Retry and a multi-file batch. Keep already dispatched work and its actual result.
- [ ] Show an unrelated row change leaves the current action alone and an authorized outgoing recovery copy still finishes from its original file. Leave a repeatable private example and any Kit gap.

## Log

- 2026-12-27T17:14Z started
