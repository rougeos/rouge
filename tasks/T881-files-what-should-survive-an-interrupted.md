---
id: T881
title: Files — What should survive an interrupted copy or move?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-26T16:40Z
parent: T799
---

## Goal

D524 calls for a report when Files restarts after an interruption. The choice here is how much information Files keeps so a person can identify the affected items.

A crash can happen just after the destination appears. An outstanding entry means the result is uncertain. It must never trigger an automatic retry or deletion.

## Choice

After a crash, should Files show which copies or moves might be unfinished?

I recommend saving source and destination paths in the private Files database until each result is confirmed or you dismiss its recovery notice. That lets you check where the file ended up. Backups may retain those names.

Keeping only counts avoids storing paths but leaves you to find the affected files. Neither option automatically repeats a copy or deletes anything.

1. Show each affected transfer with its source and destination.
2. Show only how many copies and moves need checking.

Lean: 1

## Answer

- 2026-12-26T08:49Z option 1: Show each affected transfer with its source and destination.; In any cases, Files like the other apps, will be built using a reactive UI from a SQLite db (see [the reference app] for reference). Which means that a transfer will be scheduled by the UI as an entry in a table, and a separate engine is reponsible for execution. That means that on app crash/restart, the transfer could even resume by itself potentially, or at least we'd have a record of it. Let's make sure you properly understand the app architecture I have in mind, because that will be fundamental to what we're doing here.

## Done when

- [x] Record the recovery and retention choice before adding transfer data to the Files database. Keep ordinary Quit and the running queue independent.

## Log

- 2026-12-23T15:13Z started
- 2026-12-23T15:13Z asked: After a crash, should Files show which copies or moves might be unfinished? I recommend saving source and destination paths in the private Files database until each result is confirmed or you dismiss its recovery notice. That lets you check where the file ended up. Backups may retain those names. Keeping only counts avoids storing paths but leaves you to find the affected files. Neither option automatically repeats a copy or deletes anything. (1: Show each affected transfer with its source and destination.; 2: Show only how many copies and moves need checking.)
- 2026-12-26T08:49Z answered: option 1 (Show each affected transfer with its source and destination.); In any cases, Files like the other apps, will be built using a reactive UI from a SQLite db (see [the reference app] for reference). Which means that a transfer will be scheduled by the UI as an entry in a table, and a separate engine is reponsible for execution. That means that on app crash/restart, the transfer could even resume by itself potentially, or at least we'd have a record of it. Let's make sure you properly understand the app architecture I have in mind, because that will be fundamental to what we're doing here.
- 2026-12-26T12:01Z The database is the source of truth. A window writes the requested work. A separate engine claims the row, performs the operation and records progress and the final result. Every window reads the same saved state.
  - The current in-memory queue loses the record on exit. Keep its operation checks, but do not treat it as the durable owner of the work. Resuming after a crash requires checking what actually reached the destination.
- 2026-12-26T12:17Z Reviewing where the current Files queue can accept a committed request, and what a crash after a destination appears leaves to check. No transfer data or schema changes in this review.
- 2026-12-26T12:21Z The current chooser proves the source and destination before admission, but the in-memory queue can start copying before admission returns. Files already has a private reactive database for windows. The proposed handoff writes a complete group there, then lets a session-owned engine claim each item in a separate commit before touching files.
- 2026-12-26T12:22Z Reviewed the existing queue, browser lifetime and schema at 693c96d51 against D529. A claim without a recorded outcome can already have a visible destination. Keep both locations to check and never convert a failed result write into a retryable operation.
  - The proposed first check interrupts a single file copy after publication, reopens the database and requires zero repeat dispatches. The report includes the schema migration, stale actions, unfinished work and overlap with the pending window and Skip changes. Source review only.
- 2026-12-26T14:00Z The request and claim landed in c2ec25a2f (T1637). The process interruption check kept both locations and issued no second copy on reopening. The next step is a shared progress and outcome reading, then a recovery notice for an uncertain result. Files must never resume an uncertain transfer by itself.
- 2026-12-26T14:27Z The shared reading in T1682 distinguishes work that never started, a claim with no recorded outcome and an answered request. The browser has no controls for replaying an earlier session. The recovery notice still needs a design round.
- 2026-12-26T14:29Z checked: Record the recovery and retention choice before adding transfer data to the Files database. Keep ordinary Quit and the running queue independent.
- 2026-12-26T16:40Z As in T161, the private app’s name in the owner’s words appears here as “[the reference app]”.
- 2026-12-26T16:40Z done

## Result

D529 records the request in SQLite before a separate engine takes it. Files keeps both locations for an uncertain result. The interruption trial reopened without starting a second copy. T1689 covers the recovery notice. Automatic resumption remains open.
