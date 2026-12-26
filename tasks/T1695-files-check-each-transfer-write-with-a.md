---
id: T1695
title: Files — Check each transfer write with a full database
status: done
owner: Files actions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:00Z
parent: T1694
---

## Goal

A copy or move can be refused before dispatch, or finish before Files can record the answer. Test each case with an actual SQLite page limit on an isolated database, using generated requests and a controlled producer.

T1215 predates the saved transfer queue. T1637 and T1682 cover aborted statements. Check the current queue with SQLite’s own full error and distinguish it from the full filesystem case in OS T1632.

## Done when

- [x] Refuse saving a request or claim and confirm no producer starts. Recover space, issue a fresh request and check that no old operation restarts.
- [x] Refuse a progress or result write after dispatch. Check what a second connection and a restart see. A successful file operation must never repeat or lose its only record on recovery.
- [x] Report the original error, preserved rows, later actions and any required change to Kit T1694. Use no live account or disk-filling test.

## Log

- 2026-12-26T14:53Z started: Tracing the four durable writes on the integrated queue. Each trial uses a private page limit and a recording producer.
- 2026-12-26T14:55Z Captured a private copy of T1682 tree d82b3fbfc. The request and claim commit separately. I’m observing each dispatch from a second connection and comparing the engine, mounted transfer reader and reopened database under a writer-only page limit.
- 2026-12-26T14:56Z Seven generated cases reached SQLite error 13 under a seven-page cap. Refusing request insertion, including the second insert in a group, left no rows and no producer. Refusing the claim left pending evidence, released the guard and started nothing.
  - A missed progress reading held at 100 bytes and then caught up to 700. Reopening with just the claim preserved uncertain evidence. An unsaved copy or move answer also reopened as uncertain, with no redispatch. Checking a second nested submission that rolls back its outer transaction.
- 2026-12-26T14:56Z checked: Refuse saving a request or claim and confirm no producer starts. Recover space, issue a fresh request and check that no old operation restarts.
- 2026-12-26T14:56Z checked: Refuse a progress or result write after dispatch. Check what a second connection and a restart see. A successful file operation must never repeat or lose its only record on recovery.
- 2026-12-26T14:58Z Sixteen isolated trials passed. All eight cases matched with ordinary WAL and the proposed unix-excl URI. Two connections in one process could read and write in both modes. A second submission refused inside an outer transaction rolled back both requests before handoff.
  - LiveDb preserved the original SQLite error 13 in every trial. No guard leak or duplicate work observed. No transfer change indicated. Kit T1694 still needs the physical full-volume checks from OS T1632 because a page limit cannot reproduce the mapped-file crash.
  - Replay from the repository root with bash build/t1695/replay. See build/t1695/review.md and results.log for exact controls and limits.
- 2026-12-26T14:58Z checked: Report the original error, preserved rows, later actions and any required change to Kit T1694. Use no live account or disk-filling test.
- 2026-12-26T15:00Z I replayed all eight cases in both modes. All 16 passed, including a second request failing within a transaction. I notified Kit and OS. Startup and physical capacity remain on T1694.
- 2026-12-26T15:00Z done

## Result

The queue never started work without a committed claim or repeated an uncertain operation after reopening. Matching results with two connections in both modes. No Files change needed for this trial.
