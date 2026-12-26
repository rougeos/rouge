---
id: T1695
title: Files — Check each transfer write with a full database
status: queued
owner: Files actions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T14:52Z
parent: T1694
---

## Goal

A copy or move can be refused before dispatch, or finish before Files can record the answer. Test each case with an actual SQLite page limit on an isolated database, using generated requests and a controlled producer.

T1215 predates the saved transfer queue. T1637 and T1682 cover aborted statements. Check the current queue with SQLite’s own full error and distinguish it from the full filesystem case in OS T1632.

## Done when

- [ ] Refuse saving a request or claim and confirm no producer starts. Recover space, issue a fresh request and check that no old operation restarts.
- [ ] Refuse a progress or result write after dispatch. Check what a second connection and a restart see. A successful file operation must never repeat or lose its only record on recovery.
- [ ] Report the original error, preserved rows, later actions and any required change to Kit T1694. Use no live account or disk-filling test.
