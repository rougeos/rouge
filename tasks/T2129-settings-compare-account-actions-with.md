---
id: T2129
title: Settings — Compare account actions with the stage three examples on main
status: in-progress
owner: apps-stage-three
area: apps
created: 2026-12-27
updated: 2026-12-27T16:30Z
parent: T498
---

## Goal

T2021 used proposed examples. OS T1813 now supplies the third stage on main. Compare the real example lists with the current Kit reader and a simulated Settings caller.

Check a change in allowed actions without a revision change, the last administrator and a recovered account. Use only the public example files and generated test rows. No account operations or UI work.

## Done when

- [ ] Verify the lists and allowed actions a Settings caller sees. Distinguish examples on main, simulated transitions and any unsupported operations.
- [ ] Check selection and stale actions in two readers, supply a replay and name remaining installed checks.

## Log

- 2026-12-27T16:30Z started: Comparing the published stage three lists with Kit, then replaying generated changes in two Settings readers without any account operations.
