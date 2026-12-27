---
id: T1996
title: Files — Lose the answer to a folder creation during Stop
status: in-progress
owner: Files transfer reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:29Z
parent: T1992
---

## Goal

A walk can finish its callbacks without knowing whether a folder appeared. Compare failed creation, a successful creation whose answer is lost, and an existing destination on a private temporary tree.

Check the evidence before and after reopening. Use only generated records and keep product behavior unchanged.

## Done when

- [ ] Show which outcomes can be distinguished. Check that no automatic retry, deletion or declared success follows a missing answer. Keep the earlier completed files.
- [ ] Repeat the comparison and identify any assumption the file results alone cannot establish.

## Log

- 2026-12-27T07:29Z started: Comparing a saved creation reply with a lost reply and real name collisions on a generated tree. Checking prior successes and the folder evidence separately across process restarts.
